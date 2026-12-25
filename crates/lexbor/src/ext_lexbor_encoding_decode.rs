use php_c2rust_lexbor_encoding_single::ext_lexbor_encoding_single::{lxb_encoding_single_index_ibm866, lxb_encoding_single_index_iso_8859_10, lxb_encoding_single_index_iso_8859_13, lxb_encoding_single_index_iso_8859_14, lxb_encoding_single_index_iso_8859_15, lxb_encoding_single_index_iso_8859_16, lxb_encoding_single_index_iso_8859_2, lxb_encoding_single_index_iso_8859_3, lxb_encoding_single_index_iso_8859_4, lxb_encoding_single_index_iso_8859_5, lxb_encoding_single_index_iso_8859_6, lxb_encoding_single_index_iso_8859_7, lxb_encoding_single_index_iso_8859_8, lxb_encoding_single_index_koi8_r, lxb_encoding_single_index_koi8_u, lxb_encoding_single_index_macintosh, lxb_encoding_single_index_windows_1250, lxb_encoding_single_index_windows_1251, lxb_encoding_single_index_windows_1252, lxb_encoding_single_index_windows_1253, lxb_encoding_single_index_windows_1254, lxb_encoding_single_index_windows_1255, lxb_encoding_single_index_windows_1256, lxb_encoding_single_index_windows_1257, lxb_encoding_single_index_windows_1258, lxb_encoding_single_index_windows_874, lxb_encoding_single_index_x_mac_cyrillic};
use php_c2rust_lexbor_encoding_multi::ext_lexbor_encoding_multi::{lxb_encoding_multi_big5_map, lxb_encoding_multi_euc_kr_map, lxb_encoding_multi_gb18030_map, lxb_encoding_multi_jis0212_map, lxb_encoding_multi_jis0208_map};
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
    static lxb_encoding_range_index_gb18030: [lxb_encoding_range_index_t; 207];
}
pub type size_t = usize;
pub type __int8_t = i8;
pub type __uint8_t = u8;
pub type __uint32_t = u32;
pub type int8_t = __int8_t;
pub type uint8_t = __uint8_t;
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
pub const LXB_ENCODING_ERROR_CODEPOINT: C2RustUnnamed_0 = 2097151;
pub const LXB_ENCODING_MAX_CODEPOINT: C2RustUnnamed_0 = 1114111;
pub const LXB_ENCODING_REPLACEMENT_CODEPOINT: C2RustUnnamed_0 = 65533;
pub const LXB_ENCODING_REPLACEMENT_SIZE: C2RustUnnamed_0 = 3;
pub type C2RustUnnamed_1 = ::core::ffi::c_uint;
pub const LXB_ENCODING_DECODE_CONTINUE: C2RustUnnamed_1 = 3145727;
pub const LXB_ENCODING_DECODE_ERROR: C2RustUnnamed_1 = 2097151;
pub const LXB_ENCODING_DECODE_MAX_CODEPOINT: C2RustUnnamed_1 = 1114111;
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const LXB_ENCODING_DECODE_2022_JP_UNSET: C2RustUnnamed_2 = 7;
pub const LXB_ENCODING_DECODE_2022_JP_ESCAPE: C2RustUnnamed_2 = 6;
pub const LXB_ENCODING_DECODE_2022_JP_ESCAPE_START: C2RustUnnamed_2 = 5;
pub const LXB_ENCODING_DECODE_2022_JP_TRAIL: C2RustUnnamed_2 = 4;
pub const LXB_ENCODING_DECODE_2022_JP_LEAD: C2RustUnnamed_2 = 3;
pub const LXB_ENCODING_DECODE_2022_JP_KATAKANA: C2RustUnnamed_2 = 2;
pub const LXB_ENCODING_DECODE_2022_JP_ROMAN: C2RustUnnamed_2 = 1;
pub const LXB_ENCODING_DECODE_2022_JP_ASCII: C2RustUnnamed_2 = 0;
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
    pub u: C2RustUnnamed_3,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_3 {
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
pub struct lxb_encoding_single_index_t {
    pub name: [lxb_char_t; 4],
    pub size: ::core::ffi::c_uint,
    pub codepoint: lxb_codepoint_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lxb_encoding_range_index_t {
    pub index: ::core::ffi::c_uint,
    pub codepoint: lxb_codepoint_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const LXB_ENCODING_RANGE_INDEX_GB18030_SIZE: ::core::ffi::c_int = 207
    as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_default(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    return lxb_encoding_decode_utf_8(ctx, data, end);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_auto(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    *data = end;
    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_undefined(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    *data = end;
    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_big5(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut index: uint32_t = 0;
    let mut lead: lxb_char_t = 0;
    let mut byte: lxb_char_t = 0;
    (*ctx).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    if (*ctx).u.lead != 0 as ::core::ffi::c_uint {
        if (*ctx).have_error {
            (*ctx).u.lead = 0 as ::core::ffi::c_uint;
            (*ctx).have_error = false_0 != 0;
            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
            }
            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len) > (*ctx).buffer_length
            {
                (*ctx).u.lead = 0x1 as ::core::ffi::c_uint;
                (*ctx).have_error = true_0 != 0;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            memcpy(
                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                (*ctx).replace_to as *const ::core::ffi::c_void,
                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                    .wrapping_mul((*ctx).replace_len),
            );
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            current_block = 9520865839495247062;
        } else if php_zend_type_core::value_is_nonzero((*ctx).second_codepoint) {
            if (*ctx).buffer_used.wrapping_add(2 as size_t) > (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh4 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh4 as isize) = (*ctx).u.lead
                as lxb_codepoint_t;
            let fresh5 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh5 as isize) = (*ctx).second_codepoint;
            (*ctx).u.lead = 0 as ::core::ffi::c_uint;
            (*ctx).second_codepoint = 0 as lxb_codepoint_t;
            current_block = 9520865839495247062;
        } else {
            if *data >= end {
                (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                    as lxb_status_t;
                return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
            }
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            lead = (*ctx).u.lead as lxb_char_t;
            (*ctx).u.lead = 0 as ::core::ffi::c_uint;
            current_block = 11613739197012817181;
        }
    } else {
        current_block = 9520865839495247062;
    }
    loop {
        match current_block {
            9520865839495247062 => {
                if !(*data < end) {
                    break;
                }
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh6 = *data;
                *data = (*data).offset(1);
                lead = *fresh6;
                if (lead as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
                    let fresh7 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh7 as isize) = lead as lxb_codepoint_t;
                    current_block = 9520865839495247062;
                } else if (lead as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
                    > (0xfe as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                {
                    if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                        return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                    }
                    if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                        > (*ctx).buffer_length
                    {
                        *data = (*data).offset(-1);
                        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    memcpy(
                        (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                            as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                        (*ctx).replace_to as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                            .wrapping_mul((*ctx).replace_len),
                    );
                    (*ctx).buffer_used = (*ctx)
                        .buffer_used
                        .wrapping_add((*ctx).replace_len);
                    current_block = 9520865839495247062;
                } else {
                    if *data >= end {
                        (*ctx).u.lead = lead as ::core::ffi::c_uint;
                        (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                            as lxb_status_t;
                        return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
                    }
                    current_block = 11613739197012817181;
                }
            }
            _ => {
                index = 0 as uint32_t;
                let fresh8 = *data;
                *data = (*data).offset(1);
                byte = *fresh8;
                if (byte as ::core::ffi::c_int - 0x40 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
                    <= (0x7e as ::core::ffi::c_int - 0x40 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                    || (byte as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                        <= (0xfe as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                            as ::core::ffi::c_uint
                {
                    if (byte as ::core::ffi::c_int) < 0x7f as ::core::ffi::c_int {
                        index = ((lead as ::core::ffi::c_int
                            - 0x81 as ::core::ffi::c_int) * 157 as ::core::ffi::c_int
                            + (byte as ::core::ffi::c_int - 0x40 as ::core::ffi::c_int))
                            as uint32_t;
                    } else {
                        index = ((lead as ::core::ffi::c_int
                            - 0x81 as ::core::ffi::c_int) * 157 as ::core::ffi::c_int
                            + (byte as ::core::ffi::c_int - 0x62 as ::core::ffi::c_int))
                            as uint32_t;
                    }
                }
                match index {
                    1133 => {
                        if (*ctx).buffer_used.wrapping_add(2 as size_t)
                            > (*ctx).buffer_length
                        {
                            (*ctx).u.lead = 0xca as ::core::ffi::c_uint;
                            (*ctx).second_codepoint = 0x304 as lxb_codepoint_t;
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        let fresh9 = (*ctx).buffer_used;
                        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                        *(*ctx).buffer_out.offset(fresh9 as isize) = 0xca
                            as lxb_codepoint_t;
                        let fresh10 = (*ctx).buffer_used;
                        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                        *(*ctx).buffer_out.offset(fresh10 as isize) = 0x304
                            as lxb_codepoint_t;
                        current_block = 9520865839495247062;
                    }
                    1135 => {
                        if (*ctx).buffer_used.wrapping_add(2 as size_t)
                            > (*ctx).buffer_length
                        {
                            (*ctx).u.lead = 0xca as ::core::ffi::c_uint;
                            (*ctx).second_codepoint = 0x30c as lxb_codepoint_t;
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        let fresh11 = (*ctx).buffer_used;
                        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                        *(*ctx).buffer_out.offset(fresh11 as isize) = 0xca
                            as lxb_codepoint_t;
                        let fresh12 = (*ctx).buffer_used;
                        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                        *(*ctx).buffer_out.offset(fresh12 as isize) = 0x30c
                            as lxb_codepoint_t;
                        current_block = 9520865839495247062;
                    }
                    1164 => {
                        if (*ctx).buffer_used.wrapping_add(2 as size_t)
                            > (*ctx).buffer_length
                        {
                            (*ctx).u.lead = 0xea as ::core::ffi::c_uint;
                            (*ctx).second_codepoint = 0x304 as lxb_codepoint_t;
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        let fresh13 = (*ctx).buffer_used;
                        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                        *(*ctx).buffer_out.offset(fresh13 as isize) = 0xea
                            as lxb_codepoint_t;
                        let fresh14 = (*ctx).buffer_used;
                        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                        *(*ctx).buffer_out.offset(fresh14 as isize) = 0x304
                            as lxb_codepoint_t;
                        current_block = 9520865839495247062;
                    }
                    1166 => {
                        if (*ctx).buffer_used.wrapping_add(2 as size_t)
                            > (*ctx).buffer_length
                        {
                            (*ctx).u.lead = 0xea as ::core::ffi::c_uint;
                            (*ctx).second_codepoint = 0x30c as lxb_codepoint_t;
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        let fresh15 = (*ctx).buffer_used;
                        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                        *(*ctx).buffer_out.offset(fresh15 as isize) = 0xea
                            as lxb_codepoint_t;
                        let fresh16 = (*ctx).buffer_used;
                        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                        *(*ctx).buffer_out.offset(fresh16 as isize) = 0x30c
                            as lxb_codepoint_t;
                        current_block = 9520865839495247062;
                    }
                    0 => {
                        if (byte as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
                            *data = (*data).offset(-1);
                        }
                        if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                            return LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                            > (*ctx).buffer_length
                        {
                            (*ctx).have_error = true_0 != 0;
                            (*ctx).u.lead = 0x1 as ::core::ffi::c_uint;
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        memcpy(
                            (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                            (*ctx).replace_to as *const ::core::ffi::c_void,
                            (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                .wrapping_mul((*ctx).replace_len),
                        );
                        (*ctx).buffer_used = (*ctx)
                            .buffer_used
                            .wrapping_add((*ctx).replace_len);
                        current_block = 9520865839495247062;
                    }
                    _ => {
                        (*ctx).codepoint = lxb_encoding_multi_big5_map[index as usize];
                        if (*ctx).codepoint
                            == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int
                                as lxb_codepoint_t
                        {
                            if (byte as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int
                            {
                                *data = (*data).offset(-1);
                            }
                            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                                return LXB_STATUS_ERROR as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                                > (*ctx).buffer_length
                            {
                                (*ctx).have_error = true_0 != 0;
                                (*ctx).u.lead = 0x1 as ::core::ffi::c_uint;
                                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            memcpy(
                                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                                (*ctx).replace_to as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                    .wrapping_mul((*ctx).replace_len),
                            );
                            (*ctx).buffer_used = (*ctx)
                                .buffer_used
                                .wrapping_add((*ctx).replace_len);
                            current_block = 9520865839495247062;
                        } else {
                            let fresh17 = (*ctx).buffer_used;
                            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                            *(*ctx).buffer_out.offset(fresh17 as isize) = (*ctx)
                                .codepoint;
                            current_block = 9520865839495247062;
                        }
                    }
                }
            }
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_euc_jp(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut is_jis0212: bool = false;
    let mut byte: lxb_char_t = 0;
    let mut lead: lxb_char_t = 0;
    (*ctx).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    if php_zend_type_core::value_is_nonzero((*ctx).u.euc_jp.lead as ::core::ffi::c_int) {
        if (*ctx).have_error {
            (*ctx).have_error = false_0 != 0;
            (*ctx).u.euc_jp.lead = 0 as lxb_char_t;
            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
            }
            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len) > (*ctx).buffer_length
            {
                (*ctx).have_error = true_0 != 0;
                (*ctx).u.euc_jp.lead = 0x1 as lxb_char_t;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            memcpy(
                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                (*ctx).replace_to as *const ::core::ffi::c_void,
                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                    .wrapping_mul((*ctx).replace_len),
            );
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            current_block = 13550086250199790493;
        } else {
            if *data >= end {
                (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                    as lxb_status_t;
                return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
            }
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            lead = (*ctx).u.euc_jp.lead;
            let fresh18 = *data;
            *data = (*data).offset(1);
            byte = *fresh18;
            (*ctx).u.euc_jp.lead = 0 as lxb_char_t;
            if (*ctx).u.euc_jp.is_jis0212 {
                is_jis0212 = true_0 != 0;
                (*ctx).u.euc_jp.is_jis0212 = false_0 != 0;
                current_block = 14383900745303508605;
            } else {
                current_block = 11375649625458108218;
            }
        }
    } else {
        current_block = 13550086250199790493;
    }
    loop {
        match current_block {
            13550086250199790493 => {
                if !(*data < end) {
                    break;
                }
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh19 = *data;
                *data = (*data).offset(1);
                lead = *fresh19;
                if (lead as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
                    let fresh20 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh20 as isize) = lead
                        as lxb_codepoint_t;
                    current_block = 13550086250199790493;
                } else if (lead as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
                    > (0xfe as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                    && (lead as ::core::ffi::c_int != 0x8e as ::core::ffi::c_int
                        && lead as ::core::ffi::c_int != 0x8f as ::core::ffi::c_int)
                {
                    if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                        return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                    }
                    if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                        > (*ctx).buffer_length
                    {
                        *data = (*data).offset(-1);
                        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    memcpy(
                        (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                            as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                        (*ctx).replace_to as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                            .wrapping_mul((*ctx).replace_len),
                    );
                    (*ctx).buffer_used = (*ctx)
                        .buffer_used
                        .wrapping_add((*ctx).replace_len);
                    current_block = 13550086250199790493;
                } else {
                    if *data >= end {
                        (*ctx).u.euc_jp.lead = lead;
                        (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                            as lxb_status_t;
                        return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
                    }
                    let fresh21 = *data;
                    *data = (*data).offset(1);
                    byte = *fresh21;
                    current_block = 11375649625458108218;
                }
            }
            11375649625458108218 => {
                if lead as ::core::ffi::c_int == 0x8e as ::core::ffi::c_int
                    && (byte as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                        <= (0xdf as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                            as ::core::ffi::c_uint
                {
                    let fresh22 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh22 as isize) = (0xff61
                        as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int
                        + byte as ::core::ffi::c_int) as lxb_codepoint_t;
                    current_block = 13550086250199790493;
                } else {
                    is_jis0212 = false_0 != 0;
                    if lead as ::core::ffi::c_int == 0x8f as ::core::ffi::c_int
                        && (byte as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                            as ::core::ffi::c_uint
                            <= (0xfe as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                                as ::core::ffi::c_uint
                    {
                        if *data >= end {
                            (*ctx).u.euc_jp.lead = byte;
                            (*ctx).u.euc_jp.is_jis0212 = true_0 != 0;
                            (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                                as lxb_status_t;
                            return LXB_STATUS_CONTINUE as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        lead = byte;
                        let fresh23 = *data;
                        *data = (*data).offset(1);
                        byte = *fresh23;
                        is_jis0212 = true_0 != 0;
                    }
                    current_block = 14383900745303508605;
                }
            }
            _ => {
                if (lead as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
                    > (0xfe as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                    || (byte as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                        > (0xfe as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                            as ::core::ffi::c_uint
                {
                    if (byte as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
                        *data = (*data).offset(-1);
                    }
                    if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                        return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                    }
                    if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                        > (*ctx).buffer_length
                    {
                        (*ctx).have_error = true_0 != 0;
                        (*ctx).u.euc_jp.lead = 0x1 as lxb_char_t;
                        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    memcpy(
                        (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                            as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                        (*ctx).replace_to as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                            .wrapping_mul((*ctx).replace_len),
                    );
                    (*ctx).buffer_used = (*ctx)
                        .buffer_used
                        .wrapping_add((*ctx).replace_len);
                    current_block = 13550086250199790493;
                } else {
                    (*ctx).codepoint = ((lead as ::core::ffi::c_int
                        - 0xa1 as ::core::ffi::c_int) * 94 as ::core::ffi::c_int
                        + byte as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                        as lxb_codepoint_t;
                    if is_jis0212 {
                        if (::core::mem::size_of::<[lxb_codepoint_t; 7211]>() as usize)
                            .wrapping_div(
                                ::core::mem::size_of::<lxb_codepoint_t>() as usize,
                            ) <= (*ctx).codepoint as usize
                        {
                            if (byte as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int
                            {
                                *data = (*data).offset(-1);
                            }
                            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                                return LXB_STATUS_ERROR as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                                > (*ctx).buffer_length
                            {
                                (*ctx).have_error = true_0 != 0;
                                (*ctx).u.euc_jp.lead = 0x1 as lxb_char_t;
                                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            memcpy(
                                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                                (*ctx).replace_to as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                    .wrapping_mul((*ctx).replace_len),
                            );
                            (*ctx).buffer_used = (*ctx)
                                .buffer_used
                                .wrapping_add((*ctx).replace_len);
                            current_block = 13550086250199790493;
                            continue;
                        } else {
                            (*ctx).codepoint = lxb_encoding_multi_jis0212_map[(*ctx)
                                .codepoint as usize];
                        }
                    } else if (::core::mem::size_of::<[lxb_codepoint_t; 11104]>()
                        as usize)
                        .wrapping_div(::core::mem::size_of::<lxb_codepoint_t>() as usize)
                        <= (*ctx).codepoint as usize
                    {
                        if (byte as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
                            *data = (*data).offset(-1);
                        }
                        if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                            return LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                            > (*ctx).buffer_length
                        {
                            (*ctx).have_error = true_0 != 0;
                            (*ctx).u.euc_jp.lead = 0x1 as lxb_char_t;
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        memcpy(
                            (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                            (*ctx).replace_to as *const ::core::ffi::c_void,
                            (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                .wrapping_mul((*ctx).replace_len),
                        );
                        (*ctx).buffer_used = (*ctx)
                            .buffer_used
                            .wrapping_add((*ctx).replace_len);
                        current_block = 13550086250199790493;
                        continue;
                    } else {
                        (*ctx).codepoint = lxb_encoding_multi_jis0208_map[(*ctx)
                            .codepoint as usize];
                    }
                    if (*ctx).codepoint
                        == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int
                            as lxb_codepoint_t
                    {
                        if (byte as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
                            *data = (*data).offset(-1);
                        }
                        if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                            return LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                            > (*ctx).buffer_length
                        {
                            (*ctx).have_error = true_0 != 0;
                            (*ctx).u.euc_jp.lead = 0x1 as lxb_char_t;
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        memcpy(
                            (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                            (*ctx).replace_to as *const ::core::ffi::c_void,
                            (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                .wrapping_mul((*ctx).replace_len),
                        );
                        (*ctx).buffer_used = (*ctx)
                            .buffer_used
                            .wrapping_add((*ctx).replace_len);
                        current_block = 13550086250199790493;
                    } else {
                        let fresh24 = (*ctx).buffer_used;
                        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                        *(*ctx).buffer_out.offset(fresh24 as isize) = (*ctx).codepoint;
                        current_block = 13550086250199790493;
                    }
                }
            }
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_euc_kr(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut lead: lxb_char_t = 0;
    let mut byte: lxb_char_t = 0;
    (*ctx).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    if (*ctx).u.lead != 0 as ::core::ffi::c_uint {
        if (*ctx).have_error {
            (*ctx).have_error = false_0 != 0;
            (*ctx).u.lead = 0 as ::core::ffi::c_uint;
            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
            }
            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len) > (*ctx).buffer_length
            {
                (*ctx).have_error = true_0 != 0;
                (*ctx).u.lead = 0x1 as ::core::ffi::c_uint;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            memcpy(
                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                (*ctx).replace_to as *const ::core::ffi::c_void,
                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                    .wrapping_mul((*ctx).replace_len),
            );
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            current_block = 10043043949733653460;
        } else {
            if *data >= end {
                (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                    as lxb_status_t;
                return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
            }
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            lead = (*ctx).u.lead as lxb_char_t;
            (*ctx).u.lead = 0 as ::core::ffi::c_uint;
            current_block = 16328521289502420999;
        }
    } else {
        current_block = 10043043949733653460;
    }
    loop {
        match current_block {
            10043043949733653460 => {
                if !(*data < end) {
                    break;
                }
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh25 = *data;
                *data = (*data).offset(1);
                lead = *fresh25;
                if (lead as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
                    let fresh26 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh26 as isize) = lead
                        as lxb_codepoint_t;
                    current_block = 10043043949733653460;
                } else if (lead as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
                    > (0xfe as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                {
                    if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                        return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                    }
                    if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                        > (*ctx).buffer_length
                    {
                        *data = (*data).offset(-1);
                        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    memcpy(
                        (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                            as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                        (*ctx).replace_to as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                            .wrapping_mul((*ctx).replace_len),
                    );
                    (*ctx).buffer_used = (*ctx)
                        .buffer_used
                        .wrapping_add((*ctx).replace_len);
                    current_block = 10043043949733653460;
                } else {
                    if *data == end {
                        (*ctx).u.lead = lead as ::core::ffi::c_uint;
                        (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                            as lxb_status_t;
                        return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
                    }
                    current_block = 16328521289502420999;
                }
            }
            _ => {
                let fresh27 = *data;
                *data = (*data).offset(1);
                byte = *fresh27;
                if (byte as ::core::ffi::c_int - 0x41 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
                    > (0xfe as ::core::ffi::c_int - 0x41 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                {
                    if (byte as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
                        *data = (*data).offset(-1);
                    }
                    if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                        return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                    }
                    if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                        > (*ctx).buffer_length
                    {
                        (*ctx).have_error = true_0 != 0;
                        (*ctx).u.lead = 0x1 as ::core::ffi::c_uint;
                        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    memcpy(
                        (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                            as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                        (*ctx).replace_to as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                            .wrapping_mul((*ctx).replace_len),
                    );
                    (*ctx).buffer_used = (*ctx)
                        .buffer_used
                        .wrapping_add((*ctx).replace_len);
                    current_block = 10043043949733653460;
                } else {
                    (*ctx).codepoint = ((lead as ::core::ffi::c_int
                        - 0x81 as ::core::ffi::c_int) * 190 as ::core::ffi::c_int
                        + (byte as ::core::ffi::c_int - 0x41 as ::core::ffi::c_int))
                        as lxb_codepoint_t;
                    if (*ctx).codepoint as usize
                        >= (::core::mem::size_of::<[lxb_codepoint_t; 23750]>() as usize)
                            .wrapping_div(
                                ::core::mem::size_of::<lxb_codepoint_t>() as usize,
                            )
                    {
                        if (byte as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
                            *data = (*data).offset(-1);
                        }
                        if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                            return LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                            > (*ctx).buffer_length
                        {
                            (*ctx).have_error = true_0 != 0;
                            (*ctx).u.lead = 0x1 as ::core::ffi::c_uint;
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        memcpy(
                            (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                            (*ctx).replace_to as *const ::core::ffi::c_void,
                            (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                .wrapping_mul((*ctx).replace_len),
                        );
                        (*ctx).buffer_used = (*ctx)
                            .buffer_used
                            .wrapping_add((*ctx).replace_len);
                        current_block = 10043043949733653460;
                    } else {
                        (*ctx).codepoint = lxb_encoding_multi_euc_kr_map[(*ctx).codepoint
                            as usize];
                        if (*ctx).codepoint
                            == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int
                                as lxb_codepoint_t
                        {
                            if (byte as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int
                            {
                                *data = (*data).offset(-1);
                            }
                            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                                return LXB_STATUS_ERROR as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                                > (*ctx).buffer_length
                            {
                                (*ctx).have_error = true_0 != 0;
                                (*ctx).u.lead = 0x1 as ::core::ffi::c_uint;
                                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            memcpy(
                                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                                (*ctx).replace_to as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                    .wrapping_mul((*ctx).replace_len),
                            );
                            (*ctx).buffer_used = (*ctx)
                                .buffer_used
                                .wrapping_add((*ctx).replace_len);
                            current_block = 10043043949733653460;
                        } else {
                            let fresh28 = (*ctx).buffer_used;
                            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                            *(*ctx).buffer_out.offset(fresh28 as isize) = (*ctx)
                                .codepoint;
                            current_block = 10043043949733653460;
                        }
                    }
                }
            }
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_gbk(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    return lxb_encoding_decode_gb18030(ctx, data, end);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_ibm866(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh39 = p;
            p = p.offset(1);
            let fresh40 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh40 as isize) = *fresh39 as lxb_codepoint_t;
        } else {
            let fresh41 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_ibm866[(*fresh41
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh42 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh42 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_2022_jp(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut byte: lxb_char_t = 0;
    let mut iso: *mut lxb_encoding_ctx_2022_jp_t = &raw mut (*ctx).u.iso_2022_jp;
    (*ctx).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    if (*ctx).have_error {
        (*ctx).have_error = false_0 != 0;
        if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
            return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
        }
        if (*ctx).buffer_used.wrapping_add((*ctx).replace_len) > (*ctx).buffer_length {
            (*ctx).have_error = true_0 != 0;
            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
        }
        memcpy(
            (*ctx).buffer_out.offset((*ctx).buffer_used as isize) as *mut lxb_codepoint_t
                as *mut ::core::ffi::c_void,
            (*ctx).replace_to as *const ::core::ffi::c_void,
            (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                .wrapping_mul((*ctx).replace_len),
        );
        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
    }
    if php_zend_type_core::value_is_nonzero((*iso).prepand as ::core::ffi::c_int) {
        if *data >= end {
            (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
            return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
        }
        if (*ctx).buffer_used >= (*ctx).buffer_length {
            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
        }
        byte = (*iso).prepand;
        (*iso).prepand = 0 as lxb_char_t;
        current_block = 1460073216893721837;
    } else {
        if *data >= end {
            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
        }
        current_block = 16203760046146113240;
    }
    loop {
        match current_block {
            16203760046146113240 => {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh43 = *data;
                *data = (*data).offset(1);
                byte = *fresh43;
                current_block = 1460073216893721837;
            }
            _ => {
                match (*iso).state {
                    0 => {
                        if byte as ::core::ffi::c_int == 0x1b as ::core::ffi::c_int {
                            (*iso).state = LXB_ENCODING_DECODE_2022_JP_ESCAPE_START
                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                            if *data >= end {
                                (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                                    as lxb_status_t;
                                return LXB_STATUS_CONTINUE as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            current_block = 16203760046146113240;
                        } else if (byte as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                            as ::core::ffi::c_uint
                            <= (0x7f as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_uint
                            && byte as ::core::ffi::c_int != 0xe as ::core::ffi::c_int
                            && byte as ::core::ffi::c_int != 0xf as ::core::ffi::c_int
                        {
                            (*iso).out_flag = false_0 != 0;
                            let fresh44 = (*ctx).buffer_used;
                            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                            *(*ctx).buffer_out.offset(fresh44 as isize) = byte
                                as lxb_codepoint_t;
                            if *data >= end {
                                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                            }
                            current_block = 16203760046146113240;
                        } else {
                            (*iso).out_flag = false_0 != 0;
                            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                                return LXB_STATUS_ERROR as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                                > (*ctx).buffer_length
                            {
                                (*ctx).have_error = true_0 != 0;
                                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            memcpy(
                                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                                (*ctx).replace_to as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                    .wrapping_mul((*ctx).replace_len),
                            );
                            (*ctx).buffer_used = (*ctx)
                                .buffer_used
                                .wrapping_add((*ctx).replace_len);
                            if *data >= end {
                                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                            }
                            current_block = 16203760046146113240;
                        }
                    }
                    1 => {
                        match byte as ::core::ffi::c_int {
                            27 => {
                                (*iso).state = LXB_ENCODING_DECODE_2022_JP_ESCAPE_START
                                    as ::core::ffi::c_int as ::core::ffi::c_uint;
                                if *data >= end {
                                    (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                                        as lxb_status_t;
                                    return LXB_STATUS_CONTINUE as ::core::ffi::c_int
                                        as lxb_status_t;
                                }
                                current_block = 16203760046146113240;
                                continue;
                            }
                            92 => {
                                (*iso).out_flag = false_0 != 0;
                                let fresh45 = (*ctx).buffer_used;
                                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                                *(*ctx).buffer_out.offset(fresh45 as isize) = 0xa5
                                    as lxb_codepoint_t;
                                if *data >= end {
                                    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                                }
                                current_block = 16203760046146113240;
                                continue;
                            }
                            126 => {
                                (*iso).out_flag = false_0 != 0;
                                let fresh46 = (*ctx).buffer_used;
                                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                                *(*ctx).buffer_out.offset(fresh46 as isize) = 0x203e
                                    as lxb_codepoint_t;
                                if *data >= end {
                                    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                                }
                                current_block = 16203760046146113240;
                                continue;
                            }
                            14 | 15 => {}
                            _ => {
                                if (byte as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uint
                                    <= (0x7f as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_uint
                                {
                                    (*iso).out_flag = false_0 != 0;
                                    let fresh47 = (*ctx).buffer_used;
                                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                                    *(*ctx).buffer_out.offset(fresh47 as isize) = byte
                                        as lxb_codepoint_t;
                                    if *data >= end {
                                        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                                    }
                                    current_block = 16203760046146113240;
                                    continue;
                                }
                            }
                        }
                        (*iso).out_flag = false_0 != 0;
                        if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                            return LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                            > (*ctx).buffer_length
                        {
                            (*ctx).have_error = true_0 != 0;
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        memcpy(
                            (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                            (*ctx).replace_to as *const ::core::ffi::c_void,
                            (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                .wrapping_mul((*ctx).replace_len),
                        );
                        (*ctx).buffer_used = (*ctx)
                            .buffer_used
                            .wrapping_add((*ctx).replace_len);
                        if *data >= end {
                            return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                        }
                        current_block = 16203760046146113240;
                    }
                    2 => {
                        if byte as ::core::ffi::c_int == 0x1b as ::core::ffi::c_int {
                            (*iso).state = LXB_ENCODING_DECODE_2022_JP_ESCAPE_START
                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                            if *data >= end {
                                (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                                    as lxb_status_t;
                                return LXB_STATUS_CONTINUE as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            current_block = 16203760046146113240;
                        } else if (byte as ::core::ffi::c_int
                            - 0x21 as ::core::ffi::c_int) as ::core::ffi::c_uint
                            <= (0x5f as ::core::ffi::c_int - 0x21 as ::core::ffi::c_int)
                                as ::core::ffi::c_uint
                        {
                            (*iso).out_flag = false_0 != 0;
                            let fresh48 = (*ctx).buffer_used;
                            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                            *(*ctx).buffer_out.offset(fresh48 as isize) = (0xff61
                                as ::core::ffi::c_int - 0x21 as ::core::ffi::c_int
                                + byte as ::core::ffi::c_int) as lxb_codepoint_t;
                            if *data >= end {
                                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                            }
                            current_block = 16203760046146113240;
                        } else {
                            (*iso).out_flag = false_0 != 0;
                            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                                return LXB_STATUS_ERROR as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                                > (*ctx).buffer_length
                            {
                                (*ctx).have_error = true_0 != 0;
                                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            memcpy(
                                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                                (*ctx).replace_to as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                    .wrapping_mul((*ctx).replace_len),
                            );
                            (*ctx).buffer_used = (*ctx)
                                .buffer_used
                                .wrapping_add((*ctx).replace_len);
                            if *data >= end {
                                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                            }
                            current_block = 16203760046146113240;
                        }
                    }
                    3 => {
                        if byte as ::core::ffi::c_int == 0x1b as ::core::ffi::c_int {
                            (*iso).state = LXB_ENCODING_DECODE_2022_JP_ESCAPE_START
                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                            if *data >= end {
                                (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                                    as lxb_status_t;
                                return LXB_STATUS_CONTINUE as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            current_block = 16203760046146113240;
                        } else if (byte as ::core::ffi::c_int
                            - 0x21 as ::core::ffi::c_int) as ::core::ffi::c_uint
                            <= (0x7e as ::core::ffi::c_int - 0x21 as ::core::ffi::c_int)
                                as ::core::ffi::c_uint
                        {
                            (*iso).out_flag = false_0 != 0;
                            (*iso).lead = byte;
                            (*iso).state = LXB_ENCODING_DECODE_2022_JP_TRAIL
                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                            if *data >= end {
                                (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                                    as lxb_status_t;
                                return LXB_STATUS_CONTINUE as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            current_block = 16203760046146113240;
                        } else {
                            (*iso).out_flag = false_0 != 0;
                            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                                return LXB_STATUS_ERROR as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                                > (*ctx).buffer_length
                            {
                                (*ctx).have_error = true_0 != 0;
                                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            memcpy(
                                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                                (*ctx).replace_to as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                    .wrapping_mul((*ctx).replace_len),
                            );
                            (*ctx).buffer_used = (*ctx)
                                .buffer_used
                                .wrapping_add((*ctx).replace_len);
                            if *data >= end {
                                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                            }
                            current_block = 16203760046146113240;
                        }
                    }
                    4 => {
                        if byte as ::core::ffi::c_int == 0x1b as ::core::ffi::c_int {
                            (*iso).state = LXB_ENCODING_DECODE_2022_JP_ESCAPE_START
                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                                return LXB_STATUS_ERROR as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                                > (*ctx).buffer_length
                            {
                                (*ctx).have_error = true_0 != 0;
                                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            memcpy(
                                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                                (*ctx).replace_to as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                    .wrapping_mul((*ctx).replace_len),
                            );
                            (*ctx).buffer_used = (*ctx)
                                .buffer_used
                                .wrapping_add((*ctx).replace_len);
                            if *data >= end {
                                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                            }
                            current_block = 16203760046146113240;
                        } else {
                            (*iso).state = LXB_ENCODING_DECODE_2022_JP_LEAD
                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                            if (byte as ::core::ffi::c_int - 0x21 as ::core::ffi::c_int)
                                as ::core::ffi::c_uint
                                <= (0x7e as ::core::ffi::c_int - 0x21 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uint
                            {
                                (*ctx).codepoint = (((*iso).lead as ::core::ffi::c_int
                                    - 0x21 as ::core::ffi::c_int) * 94 as ::core::ffi::c_int
                                    + byte as ::core::ffi::c_int - 0x21 as ::core::ffi::c_int)
                                    as lxb_codepoint_t;
                                (*ctx).codepoint = lxb_encoding_multi_jis0208_map[(*ctx)
                                    .codepoint as usize];
                                if (*ctx).codepoint
                                    != LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int
                                        as lxb_codepoint_t
                                {
                                    let fresh49 = (*ctx).buffer_used;
                                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                                    *(*ctx).buffer_out.offset(fresh49 as isize) = (*ctx)
                                        .codepoint;
                                    if *data >= end {
                                        return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                                    }
                                    current_block = 16203760046146113240;
                                    continue;
                                }
                            }
                            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                                return LXB_STATUS_ERROR as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                                > (*ctx).buffer_length
                            {
                                (*iso).prepand = 0x1 as lxb_char_t;
                                (*ctx).have_error = true_0 != 0;
                                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            memcpy(
                                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                                (*ctx).replace_to as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                    .wrapping_mul((*ctx).replace_len),
                            );
                            (*ctx).buffer_used = (*ctx)
                                .buffer_used
                                .wrapping_add((*ctx).replace_len);
                            if *data >= end {
                                return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                            }
                            current_block = 16203760046146113240;
                        }
                    }
                    5 => {
                        if byte as ::core::ffi::c_int == 0x24 as ::core::ffi::c_int
                            || byte as ::core::ffi::c_int == 0x28 as ::core::ffi::c_int
                        {
                            (*iso).state = LXB_ENCODING_DECODE_2022_JP_ESCAPE
                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                            (*iso).lead = byte;
                            if *data >= end {
                                (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                                    as lxb_status_t;
                                return LXB_STATUS_CONTINUE as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            current_block = 16203760046146113240;
                        } else {
                            *data = (*data).offset(-1);
                            (*iso).out_flag = false_0 != 0;
                            (*iso).state = (*ctx).u.iso_2022_jp.out_state;
                            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                                return LXB_STATUS_ERROR as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                                > (*ctx).buffer_length
                            {
                                (*iso).prepand = 0x1 as lxb_char_t;
                                (*ctx).have_error = true_0 != 0;
                                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            memcpy(
                                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                                (*ctx).replace_to as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                    .wrapping_mul((*ctx).replace_len),
                            );
                            (*ctx).buffer_used = (*ctx)
                                .buffer_used
                                .wrapping_add((*ctx).replace_len);
                            current_block = 16203760046146113240;
                        }
                    }
                    6 => {
                        (*iso).state = LXB_ENCODING_DECODE_2022_JP_UNSET
                            as ::core::ffi::c_int as ::core::ffi::c_uint;
                        if (*iso).lead as ::core::ffi::c_int
                            == 0x28 as ::core::ffi::c_int
                        {
                            if byte as ::core::ffi::c_int == 0x42 as ::core::ffi::c_int {
                                (*iso).state = LXB_ENCODING_DECODE_2022_JP_ASCII
                                    as ::core::ffi::c_int as ::core::ffi::c_uint;
                            } else if byte as ::core::ffi::c_int
                                == 0x4a as ::core::ffi::c_int
                            {
                                (*iso).state = LXB_ENCODING_DECODE_2022_JP_ROMAN
                                    as ::core::ffi::c_int as ::core::ffi::c_uint;
                            } else if byte as ::core::ffi::c_int
                                == 0x49 as ::core::ffi::c_int
                            {
                                (*iso).state = LXB_ENCODING_DECODE_2022_JP_KATAKANA
                                    as ::core::ffi::c_int as ::core::ffi::c_uint;
                            }
                        } else if (*iso).lead as ::core::ffi::c_int
                            == 0x24 as ::core::ffi::c_int
                        {
                            if byte as ::core::ffi::c_int == 0x40 as ::core::ffi::c_int
                                || byte as ::core::ffi::c_int == 0x42 as ::core::ffi::c_int
                            {
                                (*iso).state = LXB_ENCODING_DECODE_2022_JP_LEAD
                                    as ::core::ffi::c_int as ::core::ffi::c_uint;
                            }
                        }
                        if (*iso).state
                            == LXB_ENCODING_DECODE_2022_JP_UNSET as ::core::ffi::c_int
                                as ::core::ffi::c_uint
                        {
                            *data = (*data).offset(-1);
                            (*iso).out_flag = false_0 != 0;
                            (*iso).state = (*iso).out_state;
                            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                                return LXB_STATUS_ERROR as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                                > (*ctx).buffer_length
                            {
                                (*iso).prepand = (*iso).lead;
                                (*iso).lead = 0 as lxb_char_t;
                                (*ctx).have_error = true_0 != 0;
                                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            memcpy(
                                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                                (*ctx).replace_to as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                    .wrapping_mul((*ctx).replace_len),
                            );
                            (*ctx).buffer_used = (*ctx)
                                .buffer_used
                                .wrapping_add((*ctx).replace_len);
                            if (*ctx).buffer_used >= (*ctx).buffer_length {
                                (*iso).prepand = (*iso).lead;
                                (*iso).lead = 0 as lxb_char_t;
                                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            byte = (*iso).lead;
                            (*iso).lead = 0 as lxb_char_t;
                            current_block = 1460073216893721837;
                        } else {
                            (*iso).lead = 0 as lxb_char_t;
                            (*iso).out_state = (*iso).state;
                            if (*iso).out_flag {
                                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                                    return LXB_STATUS_ERROR as ::core::ffi::c_int
                                        as lxb_status_t;
                                }
                                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                                    > (*ctx).buffer_length
                                {
                                    (*ctx).have_error = true_0 != 0;
                                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                        as lxb_status_t;
                                }
                                memcpy(
                                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                                    (*ctx).replace_to as *const ::core::ffi::c_void,
                                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                        .wrapping_mul((*ctx).replace_len),
                                );
                                (*ctx).buffer_used = (*ctx)
                                    .buffer_used
                                    .wrapping_add((*ctx).replace_len);
                                if *data >= end {
                                    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
                                }
                                current_block = 16203760046146113240;
                            } else {
                                (*iso).out_flag = true_0 != 0;
                                if *data >= end {
                                    (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                                        as lxb_status_t;
                                    return LXB_STATUS_CONTINUE as ::core::ffi::c_int
                                        as lxb_status_t;
                                }
                                current_block = 16203760046146113240;
                            }
                        }
                    }
                    _ => {
                        current_block = 16203760046146113240;
                    }
                }
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_10(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh50 = p;
            p = p.offset(1);
            let fresh51 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh51 as isize) = *fresh50 as lxb_codepoint_t;
        } else {
            let fresh52 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_iso_8859_10[(*fresh52
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh53 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh53 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_13(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh54 = p;
            p = p.offset(1);
            let fresh55 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh55 as isize) = *fresh54 as lxb_codepoint_t;
        } else {
            let fresh56 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_iso_8859_13[(*fresh56
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh57 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh57 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_14(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh58 = p;
            p = p.offset(1);
            let fresh59 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh59 as isize) = *fresh58 as lxb_codepoint_t;
        } else {
            let fresh60 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_iso_8859_14[(*fresh60
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh61 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh61 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_15(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh62 = p;
            p = p.offset(1);
            let fresh63 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh63 as isize) = *fresh62 as lxb_codepoint_t;
        } else {
            let fresh64 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_iso_8859_15[(*fresh64
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh65 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh65 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_16(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh66 = p;
            p = p.offset(1);
            let fresh67 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh67 as isize) = *fresh66 as lxb_codepoint_t;
        } else {
            let fresh68 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_iso_8859_16[(*fresh68
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh69 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh69 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_2(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh70 = p;
            p = p.offset(1);
            let fresh71 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh71 as isize) = *fresh70 as lxb_codepoint_t;
        } else {
            let fresh72 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_iso_8859_2[(*fresh72
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh73 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh73 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_3(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh74 = p;
            p = p.offset(1);
            let fresh75 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh75 as isize) = *fresh74 as lxb_codepoint_t;
        } else {
            let fresh76 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_iso_8859_3[(*fresh76
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh77 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh77 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_4(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh78 = p;
            p = p.offset(1);
            let fresh79 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh79 as isize) = *fresh78 as lxb_codepoint_t;
        } else {
            let fresh80 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_iso_8859_4[(*fresh80
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh81 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh81 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_5(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh82 = p;
            p = p.offset(1);
            let fresh83 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh83 as isize) = *fresh82 as lxb_codepoint_t;
        } else {
            let fresh84 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_iso_8859_5[(*fresh84
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh85 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh85 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_6(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh86 = p;
            p = p.offset(1);
            let fresh87 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh87 as isize) = *fresh86 as lxb_codepoint_t;
        } else {
            let fresh88 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_iso_8859_6[(*fresh88
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh89 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh89 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_7(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh90 = p;
            p = p.offset(1);
            let fresh91 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh91 as isize) = *fresh90 as lxb_codepoint_t;
        } else {
            let fresh92 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_iso_8859_7[(*fresh92
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh93 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh93 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_8(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh94 = p;
            p = p.offset(1);
            let fresh95 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh95 as isize) = *fresh94 as lxb_codepoint_t;
        } else {
            let fresh96 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_iso_8859_8[(*fresh96
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh97 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh97 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_8_i(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh98 = p;
            p = p.offset(1);
            let fresh99 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh99 as isize) = *fresh98 as lxb_codepoint_t;
        } else {
            let fresh100 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_iso_8859_8[(*fresh100
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh101 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh101 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_koi8_r(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh102 = p;
            p = p.offset(1);
            let fresh103 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh103 as isize) = *fresh102 as lxb_codepoint_t;
        } else {
            let fresh104 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_koi8_r[(*fresh104
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh105 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh105 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_koi8_u(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh106 = p;
            p = p.offset(1);
            let fresh107 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh107 as isize) = *fresh106 as lxb_codepoint_t;
        } else {
            let fresh108 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_koi8_u[(*fresh108
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh109 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh109 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_shift_jis(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut byte: lxb_char_t = 0;
    let mut lead: lxb_char_t = 0;
    (*ctx).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    if (*ctx).u.lead != 0 as ::core::ffi::c_uint {
        if (*ctx).have_error {
            (*ctx).have_error = false_0 != 0;
            (*ctx).u.lead = 0 as ::core::ffi::c_uint;
            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
            }
            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len) > (*ctx).buffer_length
            {
                (*ctx).have_error = true_0 != 0;
                (*ctx).u.lead = 0x1 as ::core::ffi::c_uint;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            memcpy(
                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                (*ctx).replace_to as *const ::core::ffi::c_void,
                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                    .wrapping_mul((*ctx).replace_len),
            );
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            current_block = 10043043949733653460;
        } else {
            if *data >= end {
                (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                    as lxb_status_t;
                return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
            }
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            lead = (*ctx).u.lead as lxb_char_t;
            (*ctx).u.lead = 0 as ::core::ffi::c_uint;
            current_block = 14980240844947759754;
        }
    } else {
        current_block = 10043043949733653460;
    }
    loop {
        match current_block {
            10043043949733653460 => {
                if !(*data < end) {
                    break;
                }
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh110 = *data;
                *data = (*data).offset(1);
                lead = *fresh110;
                if lead as ::core::ffi::c_int <= 0x80 as ::core::ffi::c_int {
                    let fresh111 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh111 as isize) = lead
                        as lxb_codepoint_t;
                    current_block = 10043043949733653460;
                } else if (lead as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
                    <= (0xdf as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                {
                    let fresh112 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh112 as isize) = (0xff61
                        as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int
                        + lead as ::core::ffi::c_int) as lxb_codepoint_t;
                    current_block = 10043043949733653460;
                } else if (lead as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
                    > (0x9f as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                    && lead as ::core::ffi::c_int != 0xe0 as ::core::ffi::c_int
                    && lead as ::core::ffi::c_int != 0xfc as ::core::ffi::c_int
                {
                    if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                        return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                    }
                    if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                        > (*ctx).buffer_length
                    {
                        *data = (*data).offset(-1);
                        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    memcpy(
                        (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                            as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                        (*ctx).replace_to as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                            .wrapping_mul((*ctx).replace_len),
                    );
                    (*ctx).buffer_used = (*ctx)
                        .buffer_used
                        .wrapping_add((*ctx).replace_len);
                    current_block = 10043043949733653460;
                } else {
                    if *data >= end {
                        (*ctx).u.lead = lead as ::core::ffi::c_uint;
                        (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                            as lxb_status_t;
                        return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
                    }
                    current_block = 14980240844947759754;
                }
            }
            _ => {
                let fresh113 = *data;
                *data = (*data).offset(1);
                byte = *fresh113;
                if (byte as ::core::ffi::c_int) < 0x7f as ::core::ffi::c_int {
                    (*ctx).codepoint = 0x40 as lxb_codepoint_t;
                } else {
                    (*ctx).codepoint = 0x41 as lxb_codepoint_t;
                }
                if (lead as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int {
                    (*ctx).second_codepoint = 0x81 as lxb_codepoint_t;
                } else {
                    (*ctx).second_codepoint = 0xc1 as lxb_codepoint_t;
                }
                if (byte as ::core::ffi::c_int - 0x40 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
                    > (0x7e as ::core::ffi::c_int - 0x40 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                    && (byte as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                        > (0xfc as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int)
                            as ::core::ffi::c_uint
                {
                    if (byte as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
                        *data = (*data).offset(-1);
                    }
                    if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                        return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                    }
                    if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                        > (*ctx).buffer_length
                    {
                        (*ctx).have_error = true_0 != 0;
                        (*ctx).u.lead = 0x1 as ::core::ffi::c_uint;
                        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    memcpy(
                        (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                            as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                        (*ctx).replace_to as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                            .wrapping_mul((*ctx).replace_len),
                    );
                    (*ctx).buffer_used = (*ctx)
                        .buffer_used
                        .wrapping_add((*ctx).replace_len);
                    current_block = 10043043949733653460;
                } else {
                    (*ctx).codepoint = (lead as lxb_codepoint_t)
                        .wrapping_sub((*ctx).second_codepoint)
                        .wrapping_mul(188 as lxb_codepoint_t)
                        .wrapping_add(byte as lxb_codepoint_t)
                        .wrapping_sub((*ctx).codepoint);
                    if (*ctx).codepoint as usize
                        >= (::core::mem::size_of::<[lxb_codepoint_t; 11104]>() as usize)
                            .wrapping_div(
                                ::core::mem::size_of::<lxb_codepoint_t>() as usize,
                            )
                    {
                        if (byte as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
                            *data = (*data).offset(-1);
                        }
                        if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                            return LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                            > (*ctx).buffer_length
                        {
                            (*ctx).have_error = true_0 != 0;
                            (*ctx).u.lead = 0x1 as ::core::ffi::c_uint;
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        memcpy(
                            (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                            (*ctx).replace_to as *const ::core::ffi::c_void,
                            (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                .wrapping_mul((*ctx).replace_len),
                        );
                        (*ctx).buffer_used = (*ctx)
                            .buffer_used
                            .wrapping_add((*ctx).replace_len);
                        current_block = 10043043949733653460;
                    } else if (*ctx).codepoint.wrapping_sub(8836 as lxb_codepoint_t)
                        as ::core::ffi::c_uint
                        <= (10715 as ::core::ffi::c_int - 8836 as ::core::ffi::c_int)
                            as ::core::ffi::c_uint
                    {
                        let fresh114 = (*ctx).buffer_used;
                        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                        *(*ctx).buffer_out.offset(fresh114 as isize) = ((0xe000
                            as ::core::ffi::c_int - 8836 as ::core::ffi::c_int)
                            as lxb_codepoint_t)
                            .wrapping_add((*ctx).codepoint);
                        current_block = 10043043949733653460;
                    } else {
                        (*ctx).codepoint = lxb_encoding_multi_jis0208_map[(*ctx)
                            .codepoint as usize];
                        if (*ctx).codepoint
                            == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int
                                as lxb_codepoint_t
                        {
                            if (byte as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int
                            {
                                *data = (*data).offset(-1);
                            }
                            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                                return LXB_STATUS_ERROR as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                                > (*ctx).buffer_length
                            {
                                (*ctx).have_error = true_0 != 0;
                                (*ctx).u.lead = 0x1 as ::core::ffi::c_uint;
                                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            memcpy(
                                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                                (*ctx).replace_to as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                    .wrapping_mul((*ctx).replace_len),
                            );
                            (*ctx).buffer_used = (*ctx)
                                .buffer_used
                                .wrapping_add((*ctx).replace_len);
                            current_block = 10043043949733653460;
                        } else {
                            let fresh115 = (*ctx).buffer_used;
                            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                            *(*ctx).buffer_out.offset(fresh115 as isize) = (*ctx)
                                .codepoint;
                            current_block = 10043043949733653460;
                        }
                    }
                }
            }
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_utf_16(
    mut ctx: *mut lxb_encoding_decode_t,
    mut is_be: bool,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut lead: ::core::ffi::c_uint = 0;
    let mut unit: lxb_codepoint_t = 0;
    (*ctx).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    if (*ctx).have_error {
        (*ctx).have_error = false_0 != 0;
        if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
            return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
        }
        if (*ctx).buffer_used.wrapping_add((*ctx).replace_len) > (*ctx).buffer_length {
            (*ctx).have_error = true_0 != 0;
            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
        }
        memcpy(
            (*ctx).buffer_out.offset((*ctx).buffer_used as isize) as *mut lxb_codepoint_t
                as *mut ::core::ffi::c_void,
            (*ctx).replace_to as *const ::core::ffi::c_void,
            (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                .wrapping_mul((*ctx).replace_len),
        );
        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
    }
    if (*ctx).u.lead != 0 as ::core::ffi::c_uint {
        if *data >= end {
            (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
            return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
        }
        if (*ctx).buffer_used >= (*ctx).buffer_length {
            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
        }
        lead = (*ctx).u.lead.wrapping_sub(0x1 as ::core::ffi::c_uint);
        (*ctx).u.lead = 0 as ::core::ffi::c_uint;
        current_block = 15657803321167860789;
    } else {
        current_block = 1109700713171191020;
    }
    loop {
        match current_block {
            1109700713171191020 => {
                if !(*data < end) {
                    break;
                }
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
            }
            _ => {
                if is_be {
                    let fresh117 = *data;
                    *data = (*data).offset(1);
                    unit = (lead << 8 as ::core::ffi::c_int)
                        .wrapping_add(*fresh117 as ::core::ffi::c_uint)
                        as lxb_codepoint_t;
                } else {
                    let fresh118 = *data;
                    *data = (*data).offset(1);
                    unit = (((*fresh118 as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int) as ::core::ffi::c_uint)
                        .wrapping_add(lead) as lxb_codepoint_t;
                }
                if php_zend_type_core::value_is_nonzero((*ctx).second_codepoint) {
                    if unit.wrapping_sub(0xdc00 as lxb_codepoint_t)
                        as ::core::ffi::c_uint
                        <= (0xdfff as ::core::ffi::c_int - 0xdc00 as ::core::ffi::c_int)
                            as ::core::ffi::c_uint
                    {
                        (*ctx).codepoint = (0x10000 as lxb_codepoint_t)
                            .wrapping_add(
                                (*ctx)
                                    .second_codepoint
                                    .wrapping_sub(0xd800 as lxb_codepoint_t)
                                    << 10 as ::core::ffi::c_int,
                            )
                            .wrapping_add(unit.wrapping_sub(0xdc00 as lxb_codepoint_t));
                        (*ctx).second_codepoint = 0 as lxb_codepoint_t;
                        let fresh119 = (*ctx).buffer_used;
                        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                        *(*ctx).buffer_out.offset(fresh119 as isize) = (*ctx).codepoint;
                        current_block = 1109700713171191020;
                        continue;
                    } else {
                        *data = (*data).offset(-1);
                        (*ctx).second_codepoint = 0 as lxb_codepoint_t;
                        if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                            return LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                            > (*ctx).buffer_length
                        {
                            (*ctx).have_error = true_0 != 0;
                            (*ctx).u.lead = lead
                                .wrapping_add(0x1 as ::core::ffi::c_uint);
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        memcpy(
                            (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                            (*ctx).replace_to as *const ::core::ffi::c_void,
                            (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                .wrapping_mul((*ctx).replace_len),
                        );
                        (*ctx).buffer_used = (*ctx)
                            .buffer_used
                            .wrapping_add((*ctx).replace_len);
                        if (*ctx).buffer_used >= (*ctx).buffer_length {
                            (*ctx).u.lead = lead
                                .wrapping_add(0x1 as ::core::ffi::c_uint);
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        current_block = 15657803321167860789;
                        continue;
                    }
                } else if unit.wrapping_sub(0xd800 as lxb_codepoint_t)
                    as ::core::ffi::c_uint
                    <= (0xdfff as ::core::ffi::c_int - 0xd800 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                {
                    if unit.wrapping_sub(0xdc00 as lxb_codepoint_t)
                        as ::core::ffi::c_uint
                        <= (0xdfff as ::core::ffi::c_int - 0xdc00 as ::core::ffi::c_int)
                            as ::core::ffi::c_uint
                    {
                        if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                            return LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                            > (*ctx).buffer_length
                        {
                            (*ctx).have_error = true_0 != 0;
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        memcpy(
                            (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                            (*ctx).replace_to as *const ::core::ffi::c_void,
                            (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                .wrapping_mul((*ctx).replace_len),
                        );
                        (*ctx).buffer_used = (*ctx)
                            .buffer_used
                            .wrapping_add((*ctx).replace_len);
                        current_block = 1109700713171191020;
                        continue;
                    } else {
                        (*ctx).second_codepoint = unit;
                        if *data >= end {
                            (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                                as lxb_status_t;
                            return LXB_STATUS_CONTINUE as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                    }
                } else {
                    let fresh120 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh120 as isize) = unit;
                    current_block = 1109700713171191020;
                    continue;
                }
            }
        }
        let fresh116 = *data;
        *data = (*data).offset(1);
        lead = *fresh116 as ::core::ffi::c_uint;
        if *data >= end {
            (*ctx).u.lead = lead.wrapping_add(0x1 as ::core::ffi::c_uint);
            (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
            return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
        }
        current_block = 15657803321167860789;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_utf_16be(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    return lxb_encoding_decode_utf_16(ctx, true_0 != 0, data, end);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_utf_16le(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    return lxb_encoding_decode_utf_16(ctx, false_0 != 0, data, end);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_utf_8(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut need: ::core::ffi::c_uint = 0;
    let mut ch: lxb_char_t = 0;
    let mut p: *const lxb_char_t = *data;
    (*ctx).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    if (*ctx).have_error {
        (*ctx).have_error = false_0 != 0;
        if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
            return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
        }
        if (*ctx).buffer_used.wrapping_add((*ctx).replace_len) > (*ctx).buffer_length {
            (*ctx).have_error = true_0 != 0;
            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
        }
        memcpy(
            (*ctx).buffer_out.offset((*ctx).buffer_used as isize) as *mut lxb_codepoint_t
                as *mut ::core::ffi::c_void,
            (*ctx).replace_to as *const ::core::ffi::c_void,
            (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                .wrapping_mul((*ctx).replace_len),
        );
        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
    }
    if (*ctx).u.utf_8.need != 0 as ::core::ffi::c_uint {
        if p >= end {
            (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
            return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
        }
        if (*ctx).buffer_used >= (*ctx).buffer_length {
            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
        }
        need = (*ctx).u.utf_8.need;
        (*ctx).u.utf_8.need = 0 as ::core::ffi::c_uint;
        if php_zend_type_core::value_is_nonzero((*ctx).u.utf_8.lower as ::core::ffi::c_int) {
            ch = *p;
            if (ch as ::core::ffi::c_int) < (*ctx).u.utf_8.lower as ::core::ffi::c_int
                || ch as ::core::ffi::c_int > (*ctx).u.utf_8.upper as ::core::ffi::c_int
            {
                (*ctx).u.utf_8.lower = 0 as lxb_char_t;
                (*ctx).u.utf_8.need = 0 as ::core::ffi::c_uint;
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p;
                    (*ctx).have_error = true_0 != 0;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                current_block = 10758786907990354186;
            } else {
                p = p.offset(1);
                need = need.wrapping_sub(1);
                (*ctx).codepoint = (*ctx).codepoint << 6 as ::core::ffi::c_int
                    | (ch as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                        as lxb_codepoint_t;
                (*ctx).u.utf_8.lower = 0 as lxb_char_t;
                current_block = 10773574629466339522;
            }
        } else {
            current_block = 10773574629466339522;
        }
    } else {
        current_block = 10758786907990354186;
    }
    loop {
        match current_block {
            10773574629466339522 => {
                loop {
                    if p >= end {
                        *data = p;
                        (*ctx).u.utf_8.need = need;
                        (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                            as lxb_status_t;
                        return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
                    }
                    let fresh2 = p;
                    p = p.offset(1);
                    ch = *fresh2;
                    if (ch as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int
                        || ch as ::core::ffi::c_int > 0xbf as ::core::ffi::c_int
                    {
                        p = p.offset(-1);
                        (*ctx).u.utf_8.need = 0 as ::core::ffi::c_uint;
                        if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                            return LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                            > (*ctx).buffer_length
                        {
                            *data = p;
                            (*ctx).have_error = true_0 != 0;
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        memcpy(
                            (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                            (*ctx).replace_to as *const ::core::ffi::c_void,
                            (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                .wrapping_mul((*ctx).replace_len),
                        );
                        (*ctx).buffer_used = (*ctx)
                            .buffer_used
                            .wrapping_add((*ctx).replace_len);
                        break;
                    } else {
                        (*ctx).codepoint = (*ctx).codepoint << 6 as ::core::ffi::c_int
                            | (ch as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                                as lxb_codepoint_t;
                        need = need.wrapping_sub(1);
                        if !(need == 0 as ::core::ffi::c_uint) {
                            continue;
                        }
                        let fresh3 = (*ctx).buffer_used;
                        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                        *(*ctx).buffer_out.offset(fresh3 as isize) = (*ctx).codepoint;
                        break;
                    }
                }
                current_block = 10758786907990354186;
            }
            _ => {
                if !(p < end) {
                    break;
                }
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh0 = p;
                p = p.offset(1);
                ch = *fresh0;
                if (ch as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
                    let fresh1 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh1 as isize) = ch as lxb_codepoint_t;
                    current_block = 10758786907990354186;
                } else if ch as ::core::ffi::c_int <= 0xdf as ::core::ffi::c_int {
                    if (ch as ::core::ffi::c_int) < 0xc2 as ::core::ffi::c_int {
                        if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                            return LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                            > (*ctx).buffer_length
                        {
                            *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        memcpy(
                            (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                            (*ctx).replace_to as *const ::core::ffi::c_void,
                            (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                .wrapping_mul((*ctx).replace_len),
                        );
                        (*ctx).buffer_used = (*ctx)
                            .buffer_used
                            .wrapping_add((*ctx).replace_len);
                        current_block = 10758786907990354186;
                    } else {
                        need = 1 as ::core::ffi::c_uint;
                        (*ctx).codepoint = (ch as ::core::ffi::c_int
                            & 0x1f as ::core::ffi::c_int) as lxb_codepoint_t;
                        current_block = 10773574629466339522;
                    }
                } else if (ch as ::core::ffi::c_int) < 0xf0 as ::core::ffi::c_int {
                    need = 2 as ::core::ffi::c_uint;
                    (*ctx).codepoint = (ch as ::core::ffi::c_int
                        & 0xf as ::core::ffi::c_int) as lxb_codepoint_t;
                    if p == end {
                        if ch as ::core::ffi::c_int == 0xe0 as ::core::ffi::c_int {
                            (*ctx).u.utf_8.lower = 0xa0 as lxb_char_t;
                            (*ctx).u.utf_8.upper = 0xbf as lxb_char_t;
                        } else if ch as ::core::ffi::c_int == 0xed as ::core::ffi::c_int
                        {
                            (*ctx).u.utf_8.lower = 0x80 as lxb_char_t;
                            (*ctx).u.utf_8.upper = 0x9f as lxb_char_t;
                        }
                        *data = p;
                        (*ctx).u.utf_8.need = need;
                        (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                            as lxb_status_t;
                        return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
                    }
                    if ch as ::core::ffi::c_int == 0xe0 as ::core::ffi::c_int {
                        ch = *p;
                        if (ch as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int
                            || ch as ::core::ffi::c_int > 0xbf as ::core::ffi::c_int
                        {
                            (*ctx).u.utf_8.lower = 0 as lxb_char_t;
                            (*ctx).u.utf_8.need = 0 as ::core::ffi::c_uint;
                            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                                return LXB_STATUS_ERROR as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                                > (*ctx).buffer_length
                            {
                                *data = p;
                                (*ctx).have_error = true_0 != 0;
                                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            memcpy(
                                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                                (*ctx).replace_to as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                    .wrapping_mul((*ctx).replace_len),
                            );
                            (*ctx).buffer_used = (*ctx)
                                .buffer_used
                                .wrapping_add((*ctx).replace_len);
                            current_block = 10758786907990354186;
                        } else {
                            p = p.offset(1);
                            need = need.wrapping_sub(1);
                            (*ctx).codepoint = (*ctx).codepoint
                                << 6 as ::core::ffi::c_int
                                | (ch as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                                    as lxb_codepoint_t;
                            current_block = 10773574629466339522;
                        }
                    } else {
                        if !(ch as ::core::ffi::c_int == 0xed as ::core::ffi::c_int) {
                            current_block = 10773574629466339522;
                            continue;
                        }
                        ch = *p;
                        if (ch as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int
                            || ch as ::core::ffi::c_int > 0x9f as ::core::ffi::c_int
                        {
                            (*ctx).u.utf_8.lower = 0 as lxb_char_t;
                            (*ctx).u.utf_8.need = 0 as ::core::ffi::c_uint;
                            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                                return LXB_STATUS_ERROR as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                                > (*ctx).buffer_length
                            {
                                *data = p;
                                (*ctx).have_error = true_0 != 0;
                                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            memcpy(
                                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                                (*ctx).replace_to as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                    .wrapping_mul((*ctx).replace_len),
                            );
                            (*ctx).buffer_used = (*ctx)
                                .buffer_used
                                .wrapping_add((*ctx).replace_len);
                            current_block = 10758786907990354186;
                        } else {
                            p = p.offset(1);
                            need = need.wrapping_sub(1);
                            (*ctx).codepoint = (*ctx).codepoint
                                << 6 as ::core::ffi::c_int
                                | (ch as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                                    as lxb_codepoint_t;
                            current_block = 10773574629466339522;
                        }
                    }
                } else if (ch as ::core::ffi::c_int) < 0xf5 as ::core::ffi::c_int {
                    need = 3 as ::core::ffi::c_uint;
                    (*ctx).codepoint = (ch as ::core::ffi::c_int
                        & 0x7 as ::core::ffi::c_int) as lxb_codepoint_t;
                    if p == end {
                        if ch as ::core::ffi::c_int == 0xf0 as ::core::ffi::c_int {
                            (*ctx).u.utf_8.lower = 0x90 as lxb_char_t;
                            (*ctx).u.utf_8.upper = 0xbf as lxb_char_t;
                        } else if ch as ::core::ffi::c_int == 0xf4 as ::core::ffi::c_int
                        {
                            (*ctx).u.utf_8.lower = 0x80 as lxb_char_t;
                            (*ctx).u.utf_8.upper = 0x8f as lxb_char_t;
                        }
                        *data = p;
                        (*ctx).u.utf_8.need = need;
                        (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                            as lxb_status_t;
                        return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
                    }
                    if ch as ::core::ffi::c_int == 0xf0 as ::core::ffi::c_int {
                        ch = *p;
                        if (ch as ::core::ffi::c_int) < 0x90 as ::core::ffi::c_int
                            || ch as ::core::ffi::c_int > 0xbf as ::core::ffi::c_int
                        {
                            (*ctx).u.utf_8.lower = 0 as lxb_char_t;
                            (*ctx).u.utf_8.need = 0 as ::core::ffi::c_uint;
                            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                                return LXB_STATUS_ERROR as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                                > (*ctx).buffer_length
                            {
                                *data = p;
                                (*ctx).have_error = true_0 != 0;
                                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            memcpy(
                                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                                (*ctx).replace_to as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                    .wrapping_mul((*ctx).replace_len),
                            );
                            (*ctx).buffer_used = (*ctx)
                                .buffer_used
                                .wrapping_add((*ctx).replace_len);
                            current_block = 10758786907990354186;
                        } else {
                            p = p.offset(1);
                            need = need.wrapping_sub(1);
                            (*ctx).codepoint = (*ctx).codepoint
                                << 6 as ::core::ffi::c_int
                                | (ch as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                                    as lxb_codepoint_t;
                            current_block = 10773574629466339522;
                        }
                    } else {
                        if !(ch as ::core::ffi::c_int == 0xf4 as ::core::ffi::c_int) {
                            current_block = 10773574629466339522;
                            continue;
                        }
                        ch = *p;
                        if (ch as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int
                            || ch as ::core::ffi::c_int > 0x8f as ::core::ffi::c_int
                        {
                            (*ctx).u.utf_8.lower = 0 as lxb_char_t;
                            (*ctx).u.utf_8.need = 0 as ::core::ffi::c_uint;
                            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                                return LXB_STATUS_ERROR as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                                > (*ctx).buffer_length
                            {
                                *data = p;
                                (*ctx).have_error = true_0 != 0;
                                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            memcpy(
                                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                                (*ctx).replace_to as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                    .wrapping_mul((*ctx).replace_len),
                            );
                            (*ctx).buffer_used = (*ctx)
                                .buffer_used
                                .wrapping_add((*ctx).replace_len);
                            current_block = 10758786907990354186;
                        } else {
                            p = p.offset(1);
                            need = need.wrapping_sub(1);
                            (*ctx).codepoint = (*ctx).codepoint
                                << 6 as ::core::ffi::c_int
                                | (ch as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                                    as lxb_codepoint_t;
                            current_block = 10773574629466339522;
                        }
                    }
                } else {
                    if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                        return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                    }
                    if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                        > (*ctx).buffer_length
                    {
                        *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    memcpy(
                        (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                            as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                        (*ctx).replace_to as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                            .wrapping_mul((*ctx).replace_len),
                    );
                    (*ctx).buffer_used = (*ctx)
                        .buffer_used
                        .wrapping_add((*ctx).replace_len);
                    current_block = 10758786907990354186;
                }
            }
        }
    }
    *data = p;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_gb18030_range(
    mut index: uint32_t,
) -> lxb_codepoint_t {
    let mut mid: size_t = 0;
    let mut left: size_t = 0;
    let mut right: size_t = 0;
    let mut range: *const lxb_encoding_range_index_t = ::core::ptr::null::<
        lxb_encoding_range_index_t,
    >();
    if (index.wrapping_sub(39419 as uint32_t) as ::core::ffi::c_uint)
        < (189000 as ::core::ffi::c_int - 39419 as ::core::ffi::c_int)
            as ::core::ffi::c_uint || index > 1237575 as uint32_t
    {
        return LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t;
    }
    if index == 7457 as uint32_t {
        return 0xe7c7 as lxb_codepoint_t;
    }
    left = 0 as size_t;
    right = LXB_ENCODING_RANGE_INDEX_GB18030_SIZE as size_t;
    range = &raw const lxb_encoding_range_index_gb18030
        as *const lxb_encoding_range_index_t;
    mid = 0 as size_t;
    while left < right {
        mid = left.wrapping_add(right.wrapping_sub(left).wrapping_div(2 as size_t));
        if ((*range.offset(mid as isize)).index as uint32_t) < index {
            left = mid.wrapping_add(1 as size_t);
            if left < right && (*range.offset(left as isize)).index as uint32_t > index {
                break;
            }
        } else {
            if !((*range.offset(mid as isize)).index as uint32_t > index) {
                break;
            }
            right = mid.wrapping_sub(1 as size_t);
            if !(php_zend_type_core::value_is_positive(right)
                && (*range.offset(right as isize)).index as uint32_t <= index)
            {
                continue;
            }
            mid = right;
            break;
        }
    }
    return (*range.offset(mid as isize))
        .codepoint
        .wrapping_add(index as lxb_codepoint_t)
        .wrapping_sub((*range.offset(mid as isize)).index as lxb_codepoint_t);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_gb18030(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut current_block: u64;
    let mut pointer: uint32_t = 0;
    let mut first: lxb_char_t = 0;
    let mut second: lxb_char_t = 0;
    let mut third: lxb_char_t = 0;
    let mut offset: lxb_char_t = 0;
    second = 0 as lxb_char_t;
    (*ctx).status = LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    if (*ctx).have_error {
        (*ctx).have_error = false_0 != 0;
        if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
            return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
        }
        if (*ctx).buffer_used.wrapping_add((*ctx).replace_len) > (*ctx).buffer_length {
            (*ctx).have_error = true_0 != 0;
            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
        }
        memcpy(
            (*ctx).buffer_out.offset((*ctx).buffer_used as isize) as *mut lxb_codepoint_t
                as *mut ::core::ffi::c_void,
            (*ctx).replace_to as *const ::core::ffi::c_void,
            (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                .wrapping_mul((*ctx).replace_len),
        );
        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
    }
    if php_zend_type_core::value_is_nonzero((*ctx).u.gb18030.first as ::core::ffi::c_int) {
        if *data >= end {
            (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
            return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
        }
        if (*ctx).buffer_used >= (*ctx).buffer_length {
            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
        }
        if php_zend_type_core::value_is_nonzero((*ctx).u.gb18030.third as ::core::ffi::c_int) {
            first = (*ctx).u.gb18030.first;
            second = (*ctx).u.gb18030.second;
            third = (*ctx).u.gb18030.third;
            memset(
                &raw mut (*ctx).u.gb18030 as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<lxb_encoding_ctx_gb18030_t>() as size_t,
            );
            if (*ctx).prepend {
                let fresh29 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh29 as isize) = second as lxb_codepoint_t;
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    (*ctx).u.gb18030.first = third;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                first = third;
                (*ctx).prepend = false_0 != 0;
                current_block = 2314171313574830620;
            } else {
                current_block = 16347980309914106878;
            }
        } else if (*ctx).u.gb18030.second as ::core::ffi::c_int
            != 0 as ::core::ffi::c_int
        {
            first = (*ctx).u.gb18030.first;
            second = (*ctx).u.gb18030.second;
            memset(
                &raw mut (*ctx).u.gb18030 as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<lxb_encoding_ctx_gb18030_t>() as size_t,
            );
            current_block = 8630420860438292574;
        } else {
            first = (*ctx).u.gb18030.first;
            (*ctx).u.gb18030.first = 0 as lxb_char_t;
            if (*ctx).prepend {
                (*ctx).prepend = false_0 != 0;
                current_block = 2314171313574830620;
            } else {
                current_block = 1370270972663511769;
            }
        }
    } else {
        current_block = 7226443171521532240;
    }
    loop {
        match current_block {
            7226443171521532240 => {
                if !(*data < end) {
                    break;
                }
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh30 = *data;
                *data = (*data).offset(1);
                first = *fresh30;
                current_block = 2314171313574830620;
            }
            8630420860438292574 => {
                let fresh35 = *data;
                *data = (*data).offset(1);
                third = *fresh35;
                if (third as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
                    > (0xfe as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                {
                    *data = (*data).offset(-1);
                    if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                        return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                    }
                    if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                        > (*ctx).buffer_length
                    {
                        (*ctx).prepend = true_0 != 0;
                        (*ctx).have_error = true_0 != 0;
                        (*ctx).u.gb18030.first = second;
                        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    memcpy(
                        (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                            as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                        (*ctx).replace_to as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                            .wrapping_mul((*ctx).replace_len),
                    );
                    (*ctx).buffer_used = (*ctx)
                        .buffer_used
                        .wrapping_add((*ctx).replace_len);
                    if (*ctx).buffer_used >= (*ctx).buffer_length {
                        (*ctx).prepend = true_0 != 0;
                        (*ctx).u.gb18030.first = second;
                        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    first = second;
                    current_block = 2314171313574830620;
                } else {
                    if *data == end {
                        (*ctx).u.gb18030.first = first;
                        (*ctx).u.gb18030.second = second;
                        (*ctx).u.gb18030.third = third;
                        (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                            as lxb_status_t;
                        return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
                    }
                    current_block = 16347980309914106878;
                }
            }
            1370270972663511769 => {
                let fresh33 = *data;
                *data = (*data).offset(1);
                second = *fresh33;
                if (second as ::core::ffi::c_int - 0x30 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
                    > (0x39 as ::core::ffi::c_int - 0x30 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                {
                    offset = (if (second as ::core::ffi::c_int)
                        < 0x7f as ::core::ffi::c_int
                    {
                        0x40 as ::core::ffi::c_int
                    } else {
                        0x41 as ::core::ffi::c_int
                    }) as lxb_char_t;
                    if (second as ::core::ffi::c_int - 0x40 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                        <= (0x7e as ::core::ffi::c_int - 0x40 as ::core::ffi::c_int)
                            as ::core::ffi::c_uint
                        || (second as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int)
                            as ::core::ffi::c_uint
                            <= (0xfe as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int)
                                as ::core::ffi::c_uint
                    {
                        pointer = ((first as ::core::ffi::c_int
                            - 0x81 as ::core::ffi::c_int) * 190 as ::core::ffi::c_int
                            + (second as ::core::ffi::c_int
                                - offset as ::core::ffi::c_int)) as uint32_t;
                        (*ctx).codepoint = lxb_encoding_multi_gb18030_map[pointer
                            as usize];
                        if (*ctx).codepoint
                            == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int
                                as lxb_codepoint_t
                        {
                            if (second as ::core::ffi::c_int)
                                < 0x80 as ::core::ffi::c_int
                            {
                                *data = (*data).offset(-1);
                            }
                            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                                return LXB_STATUS_ERROR as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                                > (*ctx).buffer_length
                            {
                                (*ctx).have_error = true_0 != 0;
                                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                    as lxb_status_t;
                            }
                            memcpy(
                                (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                    as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                                (*ctx).replace_to as *const ::core::ffi::c_void,
                                (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                    .wrapping_mul((*ctx).replace_len),
                            );
                            (*ctx).buffer_used = (*ctx)
                                .buffer_used
                                .wrapping_add((*ctx).replace_len);
                            current_block = 7226443171521532240;
                        } else {
                            let fresh34 = (*ctx).buffer_used;
                            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                            *(*ctx).buffer_out.offset(fresh34 as isize) = (*ctx)
                                .codepoint;
                            current_block = 7226443171521532240;
                        }
                    } else {
                        if (second as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
                            *data = (*data).offset(-1);
                        }
                        if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                            return LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                            > (*ctx).buffer_length
                        {
                            (*ctx).have_error = true_0 != 0;
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        memcpy(
                            (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                            (*ctx).replace_to as *const ::core::ffi::c_void,
                            (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                .wrapping_mul((*ctx).replace_len),
                        );
                        (*ctx).buffer_used = (*ctx)
                            .buffer_used
                            .wrapping_add((*ctx).replace_len);
                        current_block = 7226443171521532240;
                    }
                } else {
                    if *data == end {
                        (*ctx).u.gb18030.first = first;
                        (*ctx).u.gb18030.second = second;
                        (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                            as lxb_status_t;
                        return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
                    }
                    current_block = 8630420860438292574;
                }
            }
            2314171313574830620 => {
                if (first as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
                    let fresh31 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh31 as isize) = first
                        as lxb_codepoint_t;
                    current_block = 7226443171521532240;
                } else if first as ::core::ffi::c_int == 0x80 as ::core::ffi::c_int {
                    let fresh32 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh32 as isize) = 0x20ac
                        as lxb_codepoint_t;
                    current_block = 7226443171521532240;
                } else if (first as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
                    > (0xfe as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                {
                    if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                        return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                    }
                    if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                        > (*ctx).buffer_length
                    {
                        *data = (*data).offset(-1);
                        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    memcpy(
                        (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                            as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                        (*ctx).replace_to as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                            .wrapping_mul((*ctx).replace_len),
                    );
                    (*ctx).buffer_used = (*ctx)
                        .buffer_used
                        .wrapping_add((*ctx).replace_len);
                    current_block = 7226443171521532240;
                } else {
                    if *data == end {
                        (*ctx).u.gb18030.first = first;
                        (*ctx).status = LXB_STATUS_CONTINUE as ::core::ffi::c_int
                            as lxb_status_t;
                        return LXB_STATUS_CONTINUE as ::core::ffi::c_int as lxb_status_t;
                    }
                    current_block = 1370270972663511769;
                }
            }
            _ => {
                if (**data as ::core::ffi::c_int - 0x30 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
                    > (0x39 as ::core::ffi::c_int - 0x30 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                {
                    (*ctx).prepend = true_0 != 0;
                    if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                        return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                    }
                    if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                        > (*ctx).buffer_length
                    {
                        (*ctx).prepend = true_0 != 0;
                        (*ctx).have_error = true_0 != 0;
                        (*ctx).u.gb18030.first = 0x1 as lxb_char_t;
                        (*ctx).u.gb18030.second = second;
                        (*ctx).u.gb18030.third = third;
                        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    memcpy(
                        (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                            as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                        (*ctx).replace_to as *const ::core::ffi::c_void,
                        (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                            .wrapping_mul((*ctx).replace_len),
                    );
                    (*ctx).buffer_used = (*ctx)
                        .buffer_used
                        .wrapping_add((*ctx).replace_len);
                    if (*ctx).buffer_used >= (*ctx).buffer_length {
                        (*ctx).prepend = true_0 != 0;
                        (*ctx).u.gb18030.first = 0x1 as lxb_char_t;
                        (*ctx).u.gb18030.second = second;
                        (*ctx).u.gb18030.third = third;
                        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    let fresh36 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh36 as isize) = second
                        as lxb_codepoint_t;
                    if (*ctx).buffer_used >= (*ctx).buffer_length {
                        (*ctx).prepend = true_0 != 0;
                        (*ctx).u.gb18030.first = third;
                        (*ctx).u.gb18030.second = 0 as lxb_char_t;
                        (*ctx).u.gb18030.third = 0 as lxb_char_t;
                        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    first = third;
                    current_block = 2314171313574830620;
                } else {
                    let fresh37 = *data;
                    *data = (*data).offset(1);
                    pointer = ((first as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                        * (10 as ::core::ffi::c_int * 126 as ::core::ffi::c_int
                            * 10 as ::core::ffi::c_int)
                        + (second as ::core::ffi::c_int - 0x30 as ::core::ffi::c_int)
                            * (10 as ::core::ffi::c_int * 126 as ::core::ffi::c_int)
                        + (third as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                            * 10 as ::core::ffi::c_int + *fresh37 as ::core::ffi::c_int
                        - 0x30 as ::core::ffi::c_int) as uint32_t;
                    (*ctx).codepoint = lxb_encoding_decode_gb18030_range(pointer);
                    if (*ctx).codepoint
                        == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int
                            as lxb_codepoint_t
                    {
                        if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                            return LXB_STATUS_ERROR as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                            > (*ctx).buffer_length
                        {
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        memcpy(
                            (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                                as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                            (*ctx).replace_to as *const ::core::ffi::c_void,
                            (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                                .wrapping_mul((*ctx).replace_len),
                        );
                        (*ctx).buffer_used = (*ctx)
                            .buffer_used
                            .wrapping_add((*ctx).replace_len);
                        current_block = 7226443171521532240;
                    } else {
                        let fresh38 = (*ctx).buffer_used;
                        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                        *(*ctx).buffer_out.offset(fresh38 as isize) = (*ctx).codepoint;
                        current_block = 7226443171521532240;
                    }
                }
            }
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_macintosh(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh121 = p;
            p = p.offset(1);
            let fresh122 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh122 as isize) = *fresh121 as lxb_codepoint_t;
        } else {
            let fresh123 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_macintosh[(*fresh123
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh124 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh124 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_replacement(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    *data = end;
    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_1250(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh125 = p;
            p = p.offset(1);
            let fresh126 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh126 as isize) = *fresh125 as lxb_codepoint_t;
        } else {
            let fresh127 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_windows_1250[(*fresh127
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh128 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh128 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_1251(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh129 = p;
            p = p.offset(1);
            let fresh130 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh130 as isize) = *fresh129 as lxb_codepoint_t;
        } else {
            let fresh131 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_windows_1251[(*fresh131
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh132 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh132 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_1252(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh133 = p;
            p = p.offset(1);
            let fresh134 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh134 as isize) = *fresh133 as lxb_codepoint_t;
        } else {
            let fresh135 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_windows_1252[(*fresh135
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh136 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh136 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_1253(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh137 = p;
            p = p.offset(1);
            let fresh138 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh138 as isize) = *fresh137 as lxb_codepoint_t;
        } else {
            let fresh139 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_windows_1253[(*fresh139
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh140 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh140 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_1254(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh141 = p;
            p = p.offset(1);
            let fresh142 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh142 as isize) = *fresh141 as lxb_codepoint_t;
        } else {
            let fresh143 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_windows_1254[(*fresh143
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh144 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh144 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_1255(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh145 = p;
            p = p.offset(1);
            let fresh146 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh146 as isize) = *fresh145 as lxb_codepoint_t;
        } else {
            let fresh147 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_windows_1255[(*fresh147
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh148 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh148 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_1256(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh149 = p;
            p = p.offset(1);
            let fresh150 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh150 as isize) = *fresh149 as lxb_codepoint_t;
        } else {
            let fresh151 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_windows_1256[(*fresh151
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh152 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh152 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_1257(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh153 = p;
            p = p.offset(1);
            let fresh154 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh154 as isize) = *fresh153 as lxb_codepoint_t;
        } else {
            let fresh155 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_windows_1257[(*fresh155
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh156 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh156 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_1258(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh157 = p;
            p = p.offset(1);
            let fresh158 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh158 as isize) = *fresh157 as lxb_codepoint_t;
        } else {
            let fresh159 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_windows_1258[(*fresh159
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh160 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh160 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_874(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh161 = p;
            p = p.offset(1);
            let fresh162 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh162 as isize) = *fresh161 as lxb_codepoint_t;
        } else {
            let fresh163 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_windows_874[(*fresh163
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh164 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh164 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_x_mac_cyrillic(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    let mut p: *const lxb_char_t = *data;
    while p < end {
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                *data = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh165 = p;
            p = p.offset(1);
            let fresh166 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh166 as isize) = *fresh165 as lxb_codepoint_t;
        } else {
            let fresh167 = p;
            p = p.offset(1);
            (*ctx).codepoint = lxb_encoding_single_index_x_mac_cyrillic[(*fresh167
                    as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int) as usize]
                .codepoint;
            if (*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t
            {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *data = p.offset(-(1 as ::core::ffi::c_int as isize));
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_codepoint_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (::core::mem::size_of::<lxb_codepoint_t>() as size_t)
                        .wrapping_mul((*ctx).replace_len),
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                continue;
            } else {
                if (*ctx).buffer_used >= (*ctx).buffer_length {
                    *data = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh168 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh168 as isize) = (*ctx).codepoint;
            }
        }
        *data = p;
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_x_user_defined(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_status_t {
    while *data < end {
        if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh169 = *data;
            *data = (*data).offset(1);
            let fresh170 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh170 as isize) = *fresh169 as lxb_codepoint_t;
        } else {
            if (*ctx).buffer_used >= (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh171 = *data;
            *data = (*data).offset(1);
            let fresh172 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh172 as isize) = (0xf780 as ::core::ffi::c_int
                + *fresh171 as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int)
                as lxb_codepoint_t;
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_default_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    return lxb_encoding_decode_utf_8_single(ctx, data, end);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_auto_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_undefined_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_big5_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    let mut index: uint32_t = 0;
    let mut lead: lxb_char_t = 0;
    let mut byte: lxb_char_t = 0;
    if (*ctx).u.lead != 0 as ::core::ffi::c_uint {
        if php_zend_type_core::value_is_nonzero((*ctx).second_codepoint) {
            *data = (*data).offset(1);
            (*ctx).u.lead = 0 as ::core::ffi::c_uint;
            (*ctx).codepoint = (*ctx).second_codepoint;
            (*ctx).second_codepoint = 0 as lxb_codepoint_t;
            return (*ctx).codepoint;
        }
        lead = (*ctx).u.lead as lxb_char_t;
        (*ctx).u.lead = 0 as ::core::ffi::c_uint;
    } else {
        let fresh174 = *data;
        *data = (*data).offset(1);
        lead = *fresh174;
        if (lead as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            return lead as lxb_codepoint_t;
        }
        if (lead as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
            > (0xfe as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
        {
            return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
        }
        if *data >= end {
            (*ctx).u.lead = lead as ::core::ffi::c_uint;
            return LXB_ENCODING_DECODE_CONTINUE as ::core::ffi::c_int as lxb_codepoint_t;
        }
    }
    index = 0 as uint32_t;
    byte = **data;
    if (byte as ::core::ffi::c_int - 0x40 as ::core::ffi::c_int) as ::core::ffi::c_uint
        <= (0x7e as ::core::ffi::c_int - 0x40 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
        || (byte as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
            <= (0xfe as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
    {
        if (byte as ::core::ffi::c_int) < 0x7f as ::core::ffi::c_int {
            index = ((lead as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                * 157 as ::core::ffi::c_int
                + (byte as ::core::ffi::c_int - 0x40 as ::core::ffi::c_int)) as uint32_t;
        } else {
            index = ((lead as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                * 157 as ::core::ffi::c_int
                + (byte as ::core::ffi::c_int - 0x62 as ::core::ffi::c_int)) as uint32_t;
        }
    }
    match index {
        1133 => {
            (*ctx).u.lead = lead as ::core::ffi::c_uint;
            (*ctx).second_codepoint = 0x304 as lxb_codepoint_t;
            return 0xca as lxb_codepoint_t;
        }
        1135 => {
            (*ctx).u.lead = lead as ::core::ffi::c_uint;
            (*ctx).second_codepoint = 0x30c as lxb_codepoint_t;
            return 0xca as lxb_codepoint_t;
        }
        1164 => {
            (*ctx).u.lead = lead as ::core::ffi::c_uint;
            (*ctx).second_codepoint = 0x304 as lxb_codepoint_t;
            return 0xea as lxb_codepoint_t;
        }
        1166 => {
            (*ctx).u.lead = lead as ::core::ffi::c_uint;
            (*ctx).second_codepoint = 0x30c as lxb_codepoint_t;
            return 0xea as lxb_codepoint_t;
        }
        0 => {}
        _ => {
            (*ctx).codepoint = lxb_encoding_multi_big5_map[index as usize];
            if !((*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t)
            {
                *data = (*data).offset(1);
                return (*ctx).codepoint;
            }
        }
    }
    if byte as ::core::ffi::c_int >= 0x80 as ::core::ffi::c_int {
        *data = (*data).offset(1);
    }
    return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_euc_jp_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    let mut current_block: u64;
    let mut is_jis0212: bool = false;
    let mut byte: lxb_char_t = 0;
    let mut lead: lxb_char_t = 0;
    if php_zend_type_core::value_is_nonzero((*ctx).u.euc_jp.lead as ::core::ffi::c_int) {
        lead = (*ctx).u.euc_jp.lead;
        let fresh175 = *data;
        *data = (*data).offset(1);
        byte = *fresh175;
        (*ctx).u.euc_jp.lead = 0 as lxb_char_t;
        if (*ctx).u.euc_jp.is_jis0212 {
            is_jis0212 = true_0 != 0;
            (*ctx).u.euc_jp.is_jis0212 = false_0 != 0;
            current_block = 7056256072631106650;
        } else {
            current_block = 10621817850406565538;
        }
    } else {
        let fresh176 = *data;
        *data = (*data).offset(1);
        lead = *fresh176;
        if (lead as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            return lead as lxb_codepoint_t;
        }
        if (lead as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
            > (0xfe as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
            && (lead as ::core::ffi::c_int != 0x8e as ::core::ffi::c_int
                && lead as ::core::ffi::c_int != 0x8f as ::core::ffi::c_int)
        {
            return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
        }
        if *data >= end {
            (*ctx).u.euc_jp.lead = lead;
            return LXB_ENCODING_DECODE_CONTINUE as ::core::ffi::c_int as lxb_codepoint_t;
        }
        let fresh177 = *data;
        *data = (*data).offset(1);
        byte = *fresh177;
        current_block = 10621817850406565538;
    }
    match current_block {
        10621817850406565538 => {
            if lead as ::core::ffi::c_int == 0x8e as ::core::ffi::c_int
                && (byte as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
                    <= (0xdf as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
            {
                return (0xff61 as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int
                    + byte as ::core::ffi::c_int) as lxb_codepoint_t;
            }
            is_jis0212 = false_0 != 0;
            if lead as ::core::ffi::c_int == 0x8f as ::core::ffi::c_int
                && (byte as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
                    <= (0xfe as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
            {
                if *data >= end {
                    (*ctx).u.euc_jp.lead = byte;
                    (*ctx).u.euc_jp.is_jis0212 = true_0 != 0;
                    return LXB_ENCODING_DECODE_CONTINUE as ::core::ffi::c_int
                        as lxb_codepoint_t;
                }
                lead = byte;
                let fresh178 = *data;
                *data = (*data).offset(1);
                byte = *fresh178;
                is_jis0212 = true_0 != 0;
            }
        }
        _ => {}
    }
    if !((lead as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int) as ::core::ffi::c_uint
        > (0xfe as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
        || (byte as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
            > (0xfe as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint)
    {
        (*ctx).codepoint = ((lead as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
            * 94 as ::core::ffi::c_int + byte as ::core::ffi::c_int
            - 0xa1 as ::core::ffi::c_int) as lxb_codepoint_t;
        if is_jis0212 {
            if (::core::mem::size_of::<[lxb_codepoint_t; 7211]>() as usize)
                .wrapping_div(::core::mem::size_of::<lxb_codepoint_t>() as usize)
                <= (*ctx).codepoint as usize
            {
                current_block = 11724161386541389048;
            } else {
                (*ctx).codepoint = lxb_encoding_multi_jis0212_map[(*ctx).codepoint
                    as usize];
                current_block = 18377268871191777778;
            }
        } else if (::core::mem::size_of::<[lxb_codepoint_t; 11104]>() as usize)
            .wrapping_div(::core::mem::size_of::<lxb_codepoint_t>() as usize)
            <= (*ctx).codepoint as usize
        {
            current_block = 11724161386541389048;
        } else {
            (*ctx).codepoint = lxb_encoding_multi_jis0208_map[(*ctx).codepoint as usize];
            current_block = 18377268871191777778;
        }
        match current_block {
            11724161386541389048 => {}
            _ => {
                if !((*ctx).codepoint
                    == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int
                        as lxb_codepoint_t)
                {
                    return (*ctx).codepoint;
                }
            }
        }
    }
    if (byte as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        *data = (*data).offset(-1);
    }
    return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_euc_kr_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    let mut lead: lxb_char_t = 0;
    let mut byte: lxb_char_t = 0;
    if (*ctx).u.lead != 0 as ::core::ffi::c_uint {
        lead = (*ctx).u.lead as lxb_char_t;
        (*ctx).u.lead = 0 as ::core::ffi::c_uint;
    } else {
        let fresh179 = *data;
        *data = (*data).offset(1);
        lead = *fresh179;
        if (lead as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            return lead as lxb_codepoint_t;
        }
        if (lead as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
            > (0xfe as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
        {
            return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
        }
        if *data == end {
            (*ctx).u.lead = lead as ::core::ffi::c_uint;
            return LXB_ENCODING_DECODE_CONTINUE as ::core::ffi::c_int as lxb_codepoint_t;
        }
    }
    let fresh180 = *data;
    *data = (*data).offset(1);
    byte = *fresh180;
    if !((byte as ::core::ffi::c_int - 0x41 as ::core::ffi::c_int) as ::core::ffi::c_uint
        > (0xfe as ::core::ffi::c_int - 0x41 as ::core::ffi::c_int)
            as ::core::ffi::c_uint)
    {
        (*ctx).codepoint = ((lead as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
            * 190 as ::core::ffi::c_int
            + (byte as ::core::ffi::c_int - 0x41 as ::core::ffi::c_int))
            as lxb_codepoint_t;
        if !((*ctx).codepoint as usize
            >= (::core::mem::size_of::<[lxb_codepoint_t; 23750]>() as usize)
                .wrapping_div(::core::mem::size_of::<lxb_codepoint_t>() as usize))
        {
            (*ctx).codepoint = lxb_encoding_multi_euc_kr_map[(*ctx).codepoint as usize];
            if !((*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t)
            {
                return (*ctx).codepoint;
            }
        }
    }
    if (byte as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        *data = (*data).offset(-1);
    }
    return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_gbk_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    return lxb_encoding_decode_gb18030_single(ctx, data, end);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_ibm866_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh185 = *data;
        *data = (*data).offset(1);
        return *fresh185 as lxb_codepoint_t;
    }
    let fresh186 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_ibm866[(*fresh186 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_2022_jp_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    let mut current_block: u64;
    let mut byte: lxb_char_t = 0;
    let mut iso: *mut lxb_encoding_ctx_2022_jp_t = &raw mut (*ctx).u.iso_2022_jp;
    if php_zend_type_core::value_is_nonzero((*iso).prepand as ::core::ffi::c_int) {
        byte = (*iso).prepand;
        (*iso).prepand = 0 as lxb_char_t;
        current_block = 2317284509911437859;
    } else {
        current_block = 17778012151635330486;
    }
    loop {
        match current_block {
            17778012151635330486 => {
                let fresh187 = *data;
                *data = (*data).offset(1);
                byte = *fresh187;
                current_block = 2317284509911437859;
            }
            _ => {
                match (*iso).state {
                    0 => {
                        if byte as ::core::ffi::c_int == 0x1b as ::core::ffi::c_int {
                            (*iso).state = LXB_ENCODING_DECODE_2022_JP_ESCAPE_START
                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                        } else {
                            if (byte as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                                as ::core::ffi::c_uint
                                <= (0x7f as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uint
                                && byte as ::core::ffi::c_int != 0xe as ::core::ffi::c_int
                                && byte as ::core::ffi::c_int != 0xf as ::core::ffi::c_int
                            {
                                (*iso).out_flag = false_0 != 0;
                                return byte as lxb_codepoint_t;
                            }
                            (*iso).out_flag = false_0 != 0;
                            return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                                as lxb_codepoint_t;
                        }
                    }
                    1 => {
                        match byte as ::core::ffi::c_int {
                            27 => {
                                (*iso).state = LXB_ENCODING_DECODE_2022_JP_ESCAPE_START
                                    as ::core::ffi::c_int as ::core::ffi::c_uint;
                                current_block = 10680521327981672866;
                            }
                            92 => {
                                (*iso).out_flag = false_0 != 0;
                                return 0xa5 as lxb_codepoint_t;
                            }
                            126 => {
                                (*iso).out_flag = false_0 != 0;
                                return 0x203e as lxb_codepoint_t;
                            }
                            14 | 15 => {
                                current_block = 15089075282327824602;
                            }
                            _ => {
                                if (byte as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uint
                                    <= (0x7f as ::core::ffi::c_int - 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_uint
                                {
                                    (*iso).out_flag = false_0 != 0;
                                    return byte as lxb_codepoint_t;
                                }
                                current_block = 15089075282327824602;
                            }
                        }
                        match current_block {
                            10680521327981672866 => {}
                            _ => {
                                (*iso).out_flag = false_0 != 0;
                                return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                                    as lxb_codepoint_t;
                            }
                        }
                    }
                    2 => {
                        if byte as ::core::ffi::c_int == 0x1b as ::core::ffi::c_int {
                            (*iso).state = LXB_ENCODING_DECODE_2022_JP_ESCAPE_START
                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                        } else {
                            if (byte as ::core::ffi::c_int - 0x21 as ::core::ffi::c_int)
                                as ::core::ffi::c_uint
                                <= (0x5f as ::core::ffi::c_int - 0x21 as ::core::ffi::c_int)
                                    as ::core::ffi::c_uint
                            {
                                (*iso).out_flag = false_0 != 0;
                                return (0xff61 as ::core::ffi::c_int
                                    - 0x21 as ::core::ffi::c_int + byte as ::core::ffi::c_int)
                                    as lxb_codepoint_t;
                            }
                            (*iso).out_flag = false_0 != 0;
                            return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                                as lxb_codepoint_t;
                        }
                    }
                    3 => {
                        if byte as ::core::ffi::c_int == 0x1b as ::core::ffi::c_int {
                            (*iso).state = LXB_ENCODING_DECODE_2022_JP_ESCAPE_START
                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                        } else if (byte as ::core::ffi::c_int
                            - 0x21 as ::core::ffi::c_int) as ::core::ffi::c_uint
                            <= (0x7e as ::core::ffi::c_int - 0x21 as ::core::ffi::c_int)
                                as ::core::ffi::c_uint
                        {
                            (*iso).out_flag = false_0 != 0;
                            (*iso).lead = byte;
                            (*iso).state = LXB_ENCODING_DECODE_2022_JP_TRAIL
                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                        } else {
                            (*iso).out_flag = false_0 != 0;
                            return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                                as lxb_codepoint_t;
                        }
                    }
                    4 => {
                        if byte as ::core::ffi::c_int == 0x1b as ::core::ffi::c_int {
                            (*iso).state = LXB_ENCODING_DECODE_2022_JP_ESCAPE_START
                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                            return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                                as lxb_codepoint_t;
                        }
                        (*iso).state = LXB_ENCODING_DECODE_2022_JP_LEAD
                            as ::core::ffi::c_int as ::core::ffi::c_uint;
                        if (byte as ::core::ffi::c_int - 0x21 as ::core::ffi::c_int)
                            as ::core::ffi::c_uint
                            <= (0x7e as ::core::ffi::c_int - 0x21 as ::core::ffi::c_int)
                                as ::core::ffi::c_uint
                        {
                            (*ctx).codepoint = (((*iso).lead as ::core::ffi::c_int
                                - 0x21 as ::core::ffi::c_int) * 94 as ::core::ffi::c_int
                                + byte as ::core::ffi::c_int - 0x21 as ::core::ffi::c_int)
                                as lxb_codepoint_t;
                            return lxb_encoding_multi_jis0208_map[(*ctx).codepoint
                                as usize];
                        }
                        return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                            as lxb_codepoint_t;
                    }
                    5 => {
                        if byte as ::core::ffi::c_int == 0x24 as ::core::ffi::c_int
                            || byte as ::core::ffi::c_int == 0x28 as ::core::ffi::c_int
                        {
                            (*iso).state = LXB_ENCODING_DECODE_2022_JP_ESCAPE
                                as ::core::ffi::c_int as ::core::ffi::c_uint;
                            (*iso).lead = byte;
                        } else {
                            *data = (*data).offset(-1);
                            (*iso).out_flag = false_0 != 0;
                            (*iso).state = (*ctx).u.iso_2022_jp.out_state;
                            return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                                as lxb_codepoint_t;
                        }
                    }
                    6 => {
                        (*iso).state = LXB_ENCODING_DECODE_2022_JP_UNSET
                            as ::core::ffi::c_int as ::core::ffi::c_uint;
                        if (*iso).lead as ::core::ffi::c_int
                            == 0x28 as ::core::ffi::c_int
                        {
                            if byte as ::core::ffi::c_int == 0x42 as ::core::ffi::c_int {
                                (*iso).state = LXB_ENCODING_DECODE_2022_JP_ASCII
                                    as ::core::ffi::c_int as ::core::ffi::c_uint;
                            } else if byte as ::core::ffi::c_int
                                == 0x4a as ::core::ffi::c_int
                            {
                                (*iso).state = LXB_ENCODING_DECODE_2022_JP_ROMAN
                                    as ::core::ffi::c_int as ::core::ffi::c_uint;
                            } else if byte as ::core::ffi::c_int
                                == 0x49 as ::core::ffi::c_int
                            {
                                (*iso).state = LXB_ENCODING_DECODE_2022_JP_KATAKANA
                                    as ::core::ffi::c_int as ::core::ffi::c_uint;
                            }
                        } else if (*iso).lead as ::core::ffi::c_int
                            == 0x24 as ::core::ffi::c_int
                        {
                            if byte as ::core::ffi::c_int == 0x40 as ::core::ffi::c_int
                                || byte as ::core::ffi::c_int == 0x42 as ::core::ffi::c_int
                            {
                                (*iso).state = LXB_ENCODING_DECODE_2022_JP_LEAD
                                    as ::core::ffi::c_int as ::core::ffi::c_uint;
                            }
                        }
                        if (*iso).state
                            == LXB_ENCODING_DECODE_2022_JP_UNSET as ::core::ffi::c_int
                                as ::core::ffi::c_uint
                        {
                            (*iso).prepand = (*iso).lead;
                            (*iso).lead = 0 as lxb_char_t;
                            *data = (*data).offset(-1);
                            (*iso).out_flag = false_0 != 0;
                            (*iso).state = (*iso).out_state;
                            return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                                as lxb_codepoint_t;
                        }
                        (*iso).lead = 0 as lxb_char_t;
                        (*iso).out_state = (*iso).state;
                        if (*iso).out_flag {
                            return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                                as lxb_codepoint_t;
                        }
                        (*iso).out_flag = true_0 != 0;
                    }
                    _ => {}
                }
                if *data < end {
                    current_block = 17778012151635330486;
                } else {
                    break;
                }
            }
        }
    }
    return LXB_ENCODING_DECODE_CONTINUE as ::core::ffi::c_int as lxb_codepoint_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_10_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh188 = *data;
        *data = (*data).offset(1);
        return *fresh188 as lxb_codepoint_t;
    }
    let fresh189 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_iso_8859_10[(*fresh189 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_13_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh190 = *data;
        *data = (*data).offset(1);
        return *fresh190 as lxb_codepoint_t;
    }
    let fresh191 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_iso_8859_13[(*fresh191 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_14_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh192 = *data;
        *data = (*data).offset(1);
        return *fresh192 as lxb_codepoint_t;
    }
    let fresh193 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_iso_8859_14[(*fresh193 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_15_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh194 = *data;
        *data = (*data).offset(1);
        return *fresh194 as lxb_codepoint_t;
    }
    let fresh195 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_iso_8859_15[(*fresh195 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_16_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh196 = *data;
        *data = (*data).offset(1);
        return *fresh196 as lxb_codepoint_t;
    }
    let fresh197 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_iso_8859_16[(*fresh197 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_2_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh198 = *data;
        *data = (*data).offset(1);
        return *fresh198 as lxb_codepoint_t;
    }
    let fresh199 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_iso_8859_2[(*fresh199 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_3_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh200 = *data;
        *data = (*data).offset(1);
        return *fresh200 as lxb_codepoint_t;
    }
    let fresh201 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_iso_8859_3[(*fresh201 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_4_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh202 = *data;
        *data = (*data).offset(1);
        return *fresh202 as lxb_codepoint_t;
    }
    let fresh203 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_iso_8859_4[(*fresh203 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_5_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh204 = *data;
        *data = (*data).offset(1);
        return *fresh204 as lxb_codepoint_t;
    }
    let fresh205 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_iso_8859_5[(*fresh205 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_6_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh206 = *data;
        *data = (*data).offset(1);
        return *fresh206 as lxb_codepoint_t;
    }
    let fresh207 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_iso_8859_6[(*fresh207 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_7_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh208 = *data;
        *data = (*data).offset(1);
        return *fresh208 as lxb_codepoint_t;
    }
    let fresh209 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_iso_8859_7[(*fresh209 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_8_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh210 = *data;
        *data = (*data).offset(1);
        return *fresh210 as lxb_codepoint_t;
    }
    let fresh211 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_iso_8859_8[(*fresh211 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_iso_8859_8_i_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh212 = *data;
        *data = (*data).offset(1);
        return *fresh212 as lxb_codepoint_t;
    }
    let fresh213 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_iso_8859_8[(*fresh213 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_koi8_r_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh214 = *data;
        *data = (*data).offset(1);
        return *fresh214 as lxb_codepoint_t;
    }
    let fresh215 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_koi8_r[(*fresh215 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_koi8_u_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh216 = *data;
        *data = (*data).offset(1);
        return *fresh216 as lxb_codepoint_t;
    }
    let fresh217 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_koi8_u[(*fresh217 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_shift_jis_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    let mut byte: lxb_char_t = 0;
    let mut lead: lxb_char_t = 0;
    if (*ctx).u.lead != 0 as ::core::ffi::c_uint {
        lead = (*ctx).u.lead as lxb_char_t;
        (*ctx).u.lead = 0 as ::core::ffi::c_uint;
    } else {
        let fresh218 = *data;
        *data = (*data).offset(1);
        lead = *fresh218;
        if lead as ::core::ffi::c_int <= 0x80 as ::core::ffi::c_int {
            return lead as lxb_codepoint_t;
        }
        if (lead as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
            <= (0xdf as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
        {
            return (0xff61 as ::core::ffi::c_int - 0xa1 as ::core::ffi::c_int
                + lead as ::core::ffi::c_int) as lxb_codepoint_t;
        }
        if (lead as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
            > (0x9f as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
            && lead as ::core::ffi::c_int != 0xe0 as ::core::ffi::c_int
            && lead as ::core::ffi::c_int != 0xfc as ::core::ffi::c_int
        {
            return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
        }
        if *data >= end {
            (*ctx).u.lead = lead as ::core::ffi::c_uint;
            return LXB_ENCODING_DECODE_CONTINUE as ::core::ffi::c_int as lxb_codepoint_t;
        }
    }
    let fresh219 = *data;
    *data = (*data).offset(1);
    byte = *fresh219;
    if (byte as ::core::ffi::c_int) < 0x7f as ::core::ffi::c_int {
        (*ctx).codepoint = 0x40 as lxb_codepoint_t;
    } else {
        (*ctx).codepoint = 0x41 as lxb_codepoint_t;
    }
    if (lead as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int {
        (*ctx).second_codepoint = 0x81 as lxb_codepoint_t;
    } else {
        (*ctx).second_codepoint = 0xc1 as lxb_codepoint_t;
    }
    if (byte as ::core::ffi::c_int - 0x40 as ::core::ffi::c_int) as ::core::ffi::c_uint
        <= (0x7e as ::core::ffi::c_int - 0x40 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
        || (byte as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
            <= (0xfc as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
    {
        (*ctx).codepoint = (lead as lxb_codepoint_t)
            .wrapping_sub((*ctx).second_codepoint)
            .wrapping_mul(188 as lxb_codepoint_t)
            .wrapping_add(byte as lxb_codepoint_t)
            .wrapping_sub((*ctx).codepoint);
        if !((*ctx).codepoint as usize
            >= (::core::mem::size_of::<[lxb_codepoint_t; 11104]>() as usize)
                .wrapping_div(::core::mem::size_of::<lxb_codepoint_t>() as usize))
        {
            if (*ctx).codepoint.wrapping_sub(8836 as lxb_codepoint_t)
                as ::core::ffi::c_uint
                <= (10715 as ::core::ffi::c_int - 8836 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
            {
                return ((0xe000 as ::core::ffi::c_int - 8836 as ::core::ffi::c_int)
                    as lxb_codepoint_t)
                    .wrapping_add((*ctx).codepoint);
            }
            (*ctx).codepoint = lxb_encoding_multi_jis0208_map[(*ctx).codepoint as usize];
            if !((*ctx).codepoint
                == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int as lxb_codepoint_t)
            {
                return (*ctx).codepoint;
            }
        }
    }
    if (byte as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        *data = (*data).offset(-1);
    }
    return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
}
#[inline]
unsafe extern "C" fn lxb_encoding_decode_utf_16_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut is_be: bool,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    let mut current_block: u64;
    let mut lead: ::core::ffi::c_uint = 0;
    let mut unit: lxb_codepoint_t = 0;
    if (*ctx).u.lead != 0 as ::core::ffi::c_uint {
        lead = (*ctx).u.lead.wrapping_sub(0x1 as ::core::ffi::c_uint);
        (*ctx).u.lead = 0 as ::core::ffi::c_uint;
        current_block = 5277693564945927218;
    } else {
        current_block = 10694437421195837337;
    }
    loop {
        match current_block {
            10694437421195837337 => {
                let fresh220 = *data;
                *data = (*data).offset(1);
                lead = *fresh220 as ::core::ffi::c_uint;
                if *data >= end {
                    (*ctx).u.lead = lead.wrapping_add(0x1 as ::core::ffi::c_uint);
                    return LXB_ENCODING_DECODE_CONTINUE as ::core::ffi::c_int
                        as lxb_codepoint_t;
                }
                current_block = 5277693564945927218;
            }
            _ => {
                if is_be {
                    let fresh221 = *data;
                    *data = (*data).offset(1);
                    unit = (lead << 8 as ::core::ffi::c_int)
                        .wrapping_add(*fresh221 as ::core::ffi::c_uint)
                        as lxb_codepoint_t;
                } else {
                    let fresh222 = *data;
                    *data = (*data).offset(1);
                    unit = (((*fresh222 as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int) as ::core::ffi::c_uint)
                        .wrapping_add(lead) as lxb_codepoint_t;
                }
                if php_zend_type_core::value_is_nonzero((*ctx).second_codepoint) {
                    if unit.wrapping_sub(0xdc00 as lxb_codepoint_t)
                        as ::core::ffi::c_uint
                        <= (0xdfff as ::core::ffi::c_int - 0xdc00 as ::core::ffi::c_int)
                            as ::core::ffi::c_uint
                    {
                        (*ctx).codepoint = (0x10000 as lxb_codepoint_t)
                            .wrapping_add(
                                (*ctx)
                                    .second_codepoint
                                    .wrapping_sub(0xd800 as lxb_codepoint_t)
                                    << 10 as ::core::ffi::c_int,
                            )
                            .wrapping_add(unit.wrapping_sub(0xdc00 as lxb_codepoint_t));
                        (*ctx).second_codepoint = 0 as lxb_codepoint_t;
                        return (*ctx).codepoint;
                    }
                    *data = (*data).offset(-1);
                    (*ctx).u.lead = lead.wrapping_add(0x1 as ::core::ffi::c_uint);
                    (*ctx).second_codepoint = 0 as lxb_codepoint_t;
                    return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                        as lxb_codepoint_t;
                }
                if !(unit.wrapping_sub(0xd800 as lxb_codepoint_t) as ::core::ffi::c_uint
                    <= (0xdfff as ::core::ffi::c_int - 0xd800 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint)
                {
                    break;
                }
                if unit.wrapping_sub(0xdc00 as lxb_codepoint_t) as ::core::ffi::c_uint
                    <= (0xdfff as ::core::ffi::c_int - 0xdc00 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                {
                    return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                        as lxb_codepoint_t;
                }
                (*ctx).second_codepoint = unit;
                if *data >= end {
                    return LXB_ENCODING_DECODE_CONTINUE as ::core::ffi::c_int
                        as lxb_codepoint_t;
                }
                current_block = 10694437421195837337;
            }
        }
    }
    return unit;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_utf_16be_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    return lxb_encoding_decode_utf_16_single(ctx, true_0 != 0, data, end);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_utf_16le_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    return lxb_encoding_decode_utf_16_single(ctx, false_0 != 0, data, end);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_utf_8_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    let mut current_block: u64;
    let mut needed: ::core::ffi::c_uint = 0;
    let mut ch: lxb_char_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    if (*ctx).u.utf_8.need != 0 as ::core::ffi::c_uint {
        needed = (*ctx).u.utf_8.need;
        (*ctx).u.utf_8.need = 0 as ::core::ffi::c_uint;
        if php_zend_type_core::value_is_nonzero((*ctx).u.utf_8.lower as ::core::ffi::c_int) {
            ch = **data;
            if (ch as ::core::ffi::c_int) < (*ctx).u.utf_8.lower as ::core::ffi::c_int
                || ch as ::core::ffi::c_int > (*ctx).u.utf_8.upper as ::core::ffi::c_int
            {
                current_block = 12250975010566569845;
            } else {
                *data = (*data).offset(1);
                needed = needed.wrapping_sub(1);
                (*ctx).codepoint = (*ctx).codepoint << 6 as ::core::ffi::c_int
                    | (ch as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                        as lxb_codepoint_t;
                (*ctx).u.utf_8.lower = 0 as lxb_char_t;
                current_block = 777662472977924419;
            }
        } else {
            current_block = 777662472977924419;
        }
    } else {
        let fresh173 = *data;
        *data = (*data).offset(1);
        ch = *fresh173;
        if (ch as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            return ch as lxb_codepoint_t
        } else if ch as ::core::ffi::c_int <= 0xdf as ::core::ffi::c_int {
            if (ch as ::core::ffi::c_int) < 0xc2 as ::core::ffi::c_int {
                return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                    as lxb_codepoint_t;
            }
            needed = 1 as ::core::ffi::c_uint;
            (*ctx).codepoint = (ch as ::core::ffi::c_int & 0x1f as ::core::ffi::c_int)
                as lxb_codepoint_t;
            current_block = 777662472977924419;
        } else if (ch as ::core::ffi::c_int) < 0xf0 as ::core::ffi::c_int {
            needed = 2 as ::core::ffi::c_uint;
            (*ctx).codepoint = (ch as ::core::ffi::c_int & 0xf as ::core::ffi::c_int)
                as lxb_codepoint_t;
            if *data == end {
                if ch as ::core::ffi::c_int == 0xe0 as ::core::ffi::c_int {
                    (*ctx).u.utf_8.lower = 0xa0 as lxb_char_t;
                    (*ctx).u.utf_8.upper = 0xbf as lxb_char_t;
                } else if ch as ::core::ffi::c_int == 0xed as ::core::ffi::c_int {
                    (*ctx).u.utf_8.lower = 0x80 as lxb_char_t;
                    (*ctx).u.utf_8.upper = 0x9f as lxb_char_t;
                }
                current_block = 7436136949724496841;
            } else if ch as ::core::ffi::c_int == 0xe0 as ::core::ffi::c_int {
                ch = **data;
                if (ch as ::core::ffi::c_int) < 0xa0 as ::core::ffi::c_int
                    || ch as ::core::ffi::c_int > 0xbf as ::core::ffi::c_int
                {
                    current_block = 12250975010566569845;
                } else {
                    *data = (*data).offset(1);
                    needed = needed.wrapping_sub(1);
                    (*ctx).codepoint = (*ctx).codepoint << 6 as ::core::ffi::c_int
                        | (ch as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            as lxb_codepoint_t;
                    current_block = 777662472977924419;
                }
            } else if ch as ::core::ffi::c_int == 0xed as ::core::ffi::c_int {
                ch = **data;
                if (ch as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int
                    || ch as ::core::ffi::c_int > 0x9f as ::core::ffi::c_int
                {
                    current_block = 12250975010566569845;
                } else {
                    *data = (*data).offset(1);
                    needed = needed.wrapping_sub(1);
                    (*ctx).codepoint = (*ctx).codepoint << 6 as ::core::ffi::c_int
                        | (ch as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            as lxb_codepoint_t;
                    current_block = 777662472977924419;
                }
            } else {
                current_block = 777662472977924419;
            }
        } else if (ch as ::core::ffi::c_int) < 0xf5 as ::core::ffi::c_int {
            needed = 3 as ::core::ffi::c_uint;
            (*ctx).codepoint = (ch as ::core::ffi::c_int & 0x7 as ::core::ffi::c_int)
                as lxb_codepoint_t;
            if *data == end {
                if ch as ::core::ffi::c_int == 0xf0 as ::core::ffi::c_int {
                    (*ctx).u.utf_8.lower = 0x90 as lxb_char_t;
                    (*ctx).u.utf_8.upper = 0xbf as lxb_char_t;
                } else if ch as ::core::ffi::c_int == 0xf4 as ::core::ffi::c_int {
                    (*ctx).u.utf_8.lower = 0x80 as lxb_char_t;
                    (*ctx).u.utf_8.upper = 0x8f as lxb_char_t;
                }
                current_block = 7436136949724496841;
            } else if ch as ::core::ffi::c_int == 0xf0 as ::core::ffi::c_int {
                ch = **data;
                if (ch as ::core::ffi::c_int) < 0x90 as ::core::ffi::c_int
                    || ch as ::core::ffi::c_int > 0xbf as ::core::ffi::c_int
                {
                    current_block = 12250975010566569845;
                } else {
                    *data = (*data).offset(1);
                    needed = needed.wrapping_sub(1);
                    (*ctx).codepoint = (*ctx).codepoint << 6 as ::core::ffi::c_int
                        | (ch as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            as lxb_codepoint_t;
                    current_block = 777662472977924419;
                }
            } else if ch as ::core::ffi::c_int == 0xf4 as ::core::ffi::c_int {
                ch = **data;
                if (ch as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int
                    || ch as ::core::ffi::c_int > 0x8f as ::core::ffi::c_int
                {
                    current_block = 12250975010566569845;
                } else {
                    *data = (*data).offset(1);
                    needed = needed.wrapping_sub(1);
                    (*ctx).codepoint = (*ctx).codepoint << 6 as ::core::ffi::c_int
                        | (ch as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            as lxb_codepoint_t;
                    current_block = 777662472977924419;
                }
            } else {
                current_block = 777662472977924419;
            }
        } else {
            return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t
        }
    }
    match current_block {
        777662472977924419 => {
            p = *data;
            loop {
                if !(p < end) {
                    current_block = 2754258178208450300;
                    break;
                }
                ch = *p;
                if (ch as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int
                    || ch as ::core::ffi::c_int > 0xbf as ::core::ffi::c_int
                {
                    *data = p;
                    current_block = 12250975010566569845;
                    break;
                } else {
                    (*ctx).codepoint = (*ctx).codepoint << 6 as ::core::ffi::c_int
                        | (ch as ::core::ffi::c_int & 0x3f as ::core::ffi::c_int)
                            as lxb_codepoint_t;
                    needed = needed.wrapping_sub(1);
                    if needed == 0 as ::core::ffi::c_uint {
                        *data = p.offset(1 as ::core::ffi::c_int as isize);
                        return (*ctx).codepoint;
                    }
                    p = p.offset(1);
                }
            }
            match current_block {
                12250975010566569845 => {}
                _ => {
                    *data = p;
                    current_block = 7436136949724496841;
                }
            }
        }
        _ => {}
    }
    match current_block {
        12250975010566569845 => {
            (*ctx).u.utf_8.lower = 0 as lxb_char_t;
            (*ctx).u.utf_8.need = 0 as ::core::ffi::c_uint;
            return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
        }
        _ => {
            (*ctx).u.utf_8.need = needed;
            return LXB_ENCODING_DECODE_CONTINUE as ::core::ffi::c_int as lxb_codepoint_t;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_valid_utf_8_single(
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_char_t = *data;
    if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        if (end.offset_from(p) as ::core::ffi::c_long) < 1 as ::core::ffi::c_long {
            *data = end;
            return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
        }
        cp = *p as lxb_codepoint_t;
        *data = (*data).offset(1 as ::core::ffi::c_int as isize);
    } else if *p as ::core::ffi::c_int & 0xe0 as ::core::ffi::c_int
        == 0xc0 as ::core::ffi::c_int
    {
        if (end.offset_from(p) as ::core::ffi::c_long) < 2 as ::core::ffi::c_long {
            *data = end;
            return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
        }
        cp = ((*p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            ^ 0xc0 as ::core::ffi::c_int
                & *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            << 6 as ::core::ffi::c_int) as lxb_codepoint_t;
        cp
            |= (*p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                ^ 0x80 as ::core::ffi::c_int
                    & *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                as lxb_codepoint_t;
        *data = (*data).offset(2 as ::core::ffi::c_int as isize);
    } else if *p as ::core::ffi::c_int & 0xf0 as ::core::ffi::c_int
        == 0xe0 as ::core::ffi::c_int
    {
        if (end.offset_from(p) as ::core::ffi::c_long) < 3 as ::core::ffi::c_long {
            *data = end;
            return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
        }
        cp = ((*p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            ^ 0xe0 as ::core::ffi::c_int
                & *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            << 12 as ::core::ffi::c_int) as lxb_codepoint_t;
        cp
            |= ((*p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                ^ 0x80 as ::core::ffi::c_int
                    & *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                << 6 as ::core::ffi::c_int) as lxb_codepoint_t;
        cp
            |= (*p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                ^ 0x80 as ::core::ffi::c_int
                    & *p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                as lxb_codepoint_t;
        *data = (*data).offset(3 as ::core::ffi::c_int as isize);
    } else if *p as ::core::ffi::c_int & 0xf8 as ::core::ffi::c_int
        == 0xf0 as ::core::ffi::c_int
    {
        if (end.offset_from(p) as ::core::ffi::c_long) < 4 as ::core::ffi::c_long {
            *data = end;
            return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
        }
        cp = ((*p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            ^ 0xf0 as ::core::ffi::c_int
                & *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
            << 18 as ::core::ffi::c_int) as lxb_codepoint_t;
        cp
            |= ((*p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                ^ 0x80 as ::core::ffi::c_int
                    & *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                << 12 as ::core::ffi::c_int) as lxb_codepoint_t;
        cp
            |= ((*p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                ^ 0x80 as ::core::ffi::c_int
                    & *p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                << 6 as ::core::ffi::c_int) as lxb_codepoint_t;
        cp
            |= (*p.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                ^ 0x80 as ::core::ffi::c_int
                    & *p.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                as lxb_codepoint_t;
        *data = (*data).offset(4 as ::core::ffi::c_int as isize);
    } else {
        *data = (*data).offset(1);
        return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
    }
    return cp;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_valid_utf_8_single_reverse(
    mut end: *mut *const lxb_char_t,
    mut begin: *const lxb_char_t,
) -> lxb_codepoint_t {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_char_t = *end;
    while p > begin {
        p = p.offset(-(1 as ::core::ffi::c_int as isize));
        if (*p as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
            cp = *p as lxb_codepoint_t;
            *end = p;
            return cp;
        } else if *p as ::core::ffi::c_int & 0xe0 as ::core::ffi::c_int
            == 0xc0 as ::core::ffi::c_int
        {
            if ((*end).offset_from(p) as ::core::ffi::c_long) < 2 as ::core::ffi::c_long
            {
                *end = p;
                return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                    as lxb_codepoint_t;
            }
            cp = ((*p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                ^ 0xc0 as ::core::ffi::c_int
                    & *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                << 6 as ::core::ffi::c_int) as lxb_codepoint_t;
            cp
                |= (*p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    ^ 0x80 as ::core::ffi::c_int
                        & *p.offset(1 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int) as lxb_codepoint_t;
            *end = p;
            return cp;
        } else if *p as ::core::ffi::c_int & 0xf0 as ::core::ffi::c_int
            == 0xe0 as ::core::ffi::c_int
        {
            if ((*end).offset_from(p) as ::core::ffi::c_long) < 3 as ::core::ffi::c_long
            {
                *end = p;
                return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                    as lxb_codepoint_t;
            }
            cp = ((*p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                ^ 0xe0 as ::core::ffi::c_int
                    & *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                << 12 as ::core::ffi::c_int) as lxb_codepoint_t;
            cp
                |= ((*p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    ^ 0x80 as ::core::ffi::c_int
                        & *p.offset(1 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                    as lxb_codepoint_t;
            cp
                |= (*p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    ^ 0x80 as ::core::ffi::c_int
                        & *p.offset(2 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int) as lxb_codepoint_t;
            *end = p;
            return cp;
        } else if *p as ::core::ffi::c_int & 0xf8 as ::core::ffi::c_int
            == 0xf0 as ::core::ffi::c_int
        {
            if ((*end).offset_from(p) as ::core::ffi::c_long) < 4 as ::core::ffi::c_long
            {
                *end = p;
                return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                    as lxb_codepoint_t;
            }
            cp = ((*p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                ^ 0xf0 as ::core::ffi::c_int
                    & *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int)
                << 18 as ::core::ffi::c_int) as lxb_codepoint_t;
            cp
                |= ((*p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    ^ 0x80 as ::core::ffi::c_int
                        & *p.offset(1 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int) << 12 as ::core::ffi::c_int)
                    as lxb_codepoint_t;
            cp
                |= ((*p.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    ^ 0x80 as ::core::ffi::c_int
                        & *p.offset(2 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int) << 6 as ::core::ffi::c_int)
                    as lxb_codepoint_t;
            cp
                |= (*p.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    ^ 0x80 as ::core::ffi::c_int
                        & *p.offset(3 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int) as lxb_codepoint_t;
            *end = p;
            return cp;
        } else if (*end).offset_from(p) as ::core::ffi::c_long
            >= 4 as ::core::ffi::c_long
        {
            break;
        }
    }
    *end = p;
    return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_utf_8_length(
    mut data: lxb_char_t,
) -> uint8_t {
    if (data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        return 1 as uint8_t
    } else if data as ::core::ffi::c_int & 0xe0 as ::core::ffi::c_int
        == 0xc0 as ::core::ffi::c_int
    {
        return 2 as uint8_t
    } else if data as ::core::ffi::c_int & 0xf0 as ::core::ffi::c_int
        == 0xe0 as ::core::ffi::c_int
    {
        return 3 as uint8_t
    } else if data as ::core::ffi::c_int & 0xf8 as ::core::ffi::c_int
        == 0xf0 as ::core::ffi::c_int
    {
        return 4 as uint8_t
    }
    return 0 as uint8_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_gb18030_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    let mut current_block: u64;
    let mut pointer: uint32_t = 0;
    let mut first: lxb_char_t = 0;
    let mut second: lxb_char_t = 0;
    let mut third: lxb_char_t = 0;
    let mut offset: lxb_char_t = 0;
    second = 0 as lxb_char_t;
    if php_zend_type_core::value_is_nonzero((*ctx).u.gb18030.first as ::core::ffi::c_int) {
        if php_zend_type_core::value_is_nonzero((*ctx).u.gb18030.third as ::core::ffi::c_int) {
            first = (*ctx).u.gb18030.first;
            second = (*ctx).u.gb18030.second;
            third = (*ctx).u.gb18030.third;
            memset(
                &raw mut (*ctx).u.gb18030 as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<lxb_encoding_ctx_gb18030_t>() as size_t,
            );
            if (*ctx).prepend {
                (*ctx).u.gb18030.first = third;
                return second as lxb_codepoint_t;
            }
            current_block = 3731578585701513232;
        } else if (*ctx).u.gb18030.second as ::core::ffi::c_int
            != 0 as ::core::ffi::c_int
        {
            first = (*ctx).u.gb18030.first;
            second = (*ctx).u.gb18030.second;
            memset(
                &raw mut (*ctx).u.gb18030 as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<lxb_encoding_ctx_gb18030_t>() as size_t,
            );
            current_block = 2051870791920334262;
        } else {
            first = (*ctx).u.gb18030.first;
            (*ctx).u.gb18030.first = 0 as lxb_char_t;
            if (*ctx).prepend {
                (*ctx).prepend = false_0 != 0;
                current_block = 11245023813072789546;
            } else {
                current_block = 5660671590713195205;
            }
        }
    } else {
        let fresh181 = *data;
        *data = (*data).offset(1);
        first = *fresh181;
        current_block = 11245023813072789546;
    }
    match current_block {
        11245023813072789546 => {
            if (first as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
                return first as lxb_codepoint_t;
            }
            if first as ::core::ffi::c_int == 0x80 as ::core::ffi::c_int {
                return 0x20ac as lxb_codepoint_t;
            }
            if (first as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
                > (0xfe as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
            {
                return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                    as lxb_codepoint_t;
            }
            if *data == end {
                (*ctx).u.gb18030.first = first;
                return LXB_ENCODING_DECODE_CONTINUE as ::core::ffi::c_int
                    as lxb_codepoint_t;
            }
            current_block = 5660671590713195205;
        }
        _ => {}
    }
    match current_block {
        5660671590713195205 => {
            let fresh182 = *data;
            *data = (*data).offset(1);
            second = *fresh182;
            if (second as ::core::ffi::c_int - 0x30 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
                > (0x39 as ::core::ffi::c_int - 0x30 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
            {
                offset = (if (second as ::core::ffi::c_int) < 0x7f as ::core::ffi::c_int
                {
                    0x40 as ::core::ffi::c_int
                } else {
                    0x41 as ::core::ffi::c_int
                }) as lxb_char_t;
                if (second as ::core::ffi::c_int - 0x40 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
                    <= (0x7e as ::core::ffi::c_int - 0x40 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                    || (second as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint
                        <= (0xfe as ::core::ffi::c_int - 0x80 as ::core::ffi::c_int)
                            as ::core::ffi::c_uint
                {
                    pointer = ((first as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                        * 190 as ::core::ffi::c_int
                        + (second as ::core::ffi::c_int - offset as ::core::ffi::c_int))
                        as uint32_t;
                    (*ctx).codepoint = lxb_encoding_multi_gb18030_map[pointer as usize];
                    if !((*ctx).codepoint
                        == LXB_ENCODING_ERROR_CODEPOINT as ::core::ffi::c_int
                            as lxb_codepoint_t)
                    {
                        return (*ctx).codepoint;
                    }
                }
                if (second as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
                    *data = (*data).offset(-1);
                }
                return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                    as lxb_codepoint_t;
            } else if *data == end {
                (*ctx).u.gb18030.first = first;
                (*ctx).u.gb18030.second = second;
                return LXB_ENCODING_DECODE_CONTINUE as ::core::ffi::c_int
                    as lxb_codepoint_t;
            }
            current_block = 2051870791920334262;
        }
        _ => {}
    }
    match current_block {
        2051870791920334262 => {
            let fresh183 = *data;
            *data = (*data).offset(1);
            third = *fresh183;
            if (third as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
                > (0xfe as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
            {
                *data = (*data).offset(-1);
                (*ctx).prepend = true_0 != 0;
                (*ctx).u.gb18030.first = second;
                return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int
                    as lxb_codepoint_t;
            }
            if *data == end {
                (*ctx).u.gb18030.first = first;
                (*ctx).u.gb18030.second = second;
                (*ctx).u.gb18030.third = third;
                return LXB_ENCODING_DECODE_CONTINUE as ::core::ffi::c_int
                    as lxb_codepoint_t;
            }
        }
        _ => {}
    }
    if (**data as ::core::ffi::c_int - 0x30 as ::core::ffi::c_int) as ::core::ffi::c_uint
        > (0x39 as ::core::ffi::c_int - 0x30 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
    {
        (*ctx).prepend = true_0 != 0;
        (*ctx).u.gb18030.first = 0x1 as lxb_char_t;
        (*ctx).u.gb18030.second = second;
        (*ctx).u.gb18030.third = third;
        return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
    }
    let fresh184 = *data;
    *data = (*data).offset(1);
    pointer = ((first as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
        * (10 as ::core::ffi::c_int * 126 as ::core::ffi::c_int
            * 10 as ::core::ffi::c_int)
        + (second as ::core::ffi::c_int - 0x30 as ::core::ffi::c_int)
            * (10 as ::core::ffi::c_int * 126 as ::core::ffi::c_int)
        + (third as ::core::ffi::c_int - 0x81 as ::core::ffi::c_int)
            * 10 as ::core::ffi::c_int + *fresh184 as ::core::ffi::c_int
        - 0x30 as ::core::ffi::c_int) as uint32_t;
    return lxb_encoding_decode_gb18030_range(pointer);
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_macintosh_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh223 = *data;
        *data = (*data).offset(1);
        return *fresh223 as lxb_codepoint_t;
    }
    let fresh224 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_macintosh[(*fresh224 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_replacement_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    return LXB_ENCODING_DECODE_ERROR as ::core::ffi::c_int as lxb_codepoint_t;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_1250_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh225 = *data;
        *data = (*data).offset(1);
        return *fresh225 as lxb_codepoint_t;
    }
    let fresh226 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_windows_1250[(*fresh226 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_1251_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh227 = *data;
        *data = (*data).offset(1);
        return *fresh227 as lxb_codepoint_t;
    }
    let fresh228 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_windows_1251[(*fresh228 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_1252_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh229 = *data;
        *data = (*data).offset(1);
        return *fresh229 as lxb_codepoint_t;
    }
    let fresh230 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_windows_1252[(*fresh230 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_1253_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh231 = *data;
        *data = (*data).offset(1);
        return *fresh231 as lxb_codepoint_t;
    }
    let fresh232 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_windows_1253[(*fresh232 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_1254_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh233 = *data;
        *data = (*data).offset(1);
        return *fresh233 as lxb_codepoint_t;
    }
    let fresh234 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_windows_1254[(*fresh234 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_1255_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh235 = *data;
        *data = (*data).offset(1);
        return *fresh235 as lxb_codepoint_t;
    }
    let fresh236 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_windows_1255[(*fresh236 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_1256_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh237 = *data;
        *data = (*data).offset(1);
        return *fresh237 as lxb_codepoint_t;
    }
    let fresh238 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_windows_1256[(*fresh238 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_1257_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh239 = *data;
        *data = (*data).offset(1);
        return *fresh239 as lxb_codepoint_t;
    }
    let fresh240 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_windows_1257[(*fresh240 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_1258_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh241 = *data;
        *data = (*data).offset(1);
        return *fresh241 as lxb_codepoint_t;
    }
    let fresh242 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_windows_1258[(*fresh242 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_windows_874_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh243 = *data;
        *data = (*data).offset(1);
        return *fresh243 as lxb_codepoint_t;
    }
    let fresh244 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_windows_874[(*fresh244 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_x_mac_cyrillic_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh245 = *data;
        *data = (*data).offset(1);
        return *fresh245 as lxb_codepoint_t;
    }
    let fresh246 = *data;
    *data = (*data).offset(1);
    return lxb_encoding_single_index_x_mac_cyrillic[(*fresh246 as ::core::ffi::c_int
            - 0x80 as ::core::ffi::c_int) as usize]
        .codepoint;
}
#[no_mangle]
pub unsafe extern "C" fn lxb_encoding_decode_x_user_defined_single(
    mut ctx: *mut lxb_encoding_decode_t,
    mut data: *mut *const lxb_char_t,
    mut end: *const lxb_char_t,
) -> lxb_codepoint_t {
    if (**data as ::core::ffi::c_int) < 0x80 as ::core::ffi::c_int {
        let fresh247 = *data;
        *data = (*data).offset(1);
        return *fresh247 as lxb_codepoint_t;
    }
    let fresh248 = *data;
    *data = (*data).offset(1);
    return (0xf780 as ::core::ffi::c_int + *fresh248 as ::core::ffi::c_int
        - 0x80 as ::core::ffi::c_int) as lxb_codepoint_t;
}
