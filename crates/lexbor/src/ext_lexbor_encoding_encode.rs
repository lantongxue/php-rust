use crate::ext_lexbor_encoding_range::lxb_encoding_range_index_gb18030;
use php_zend_helpers::sys::{memcpy};
use php_c2rust_lexbor_encoding_single::ext_lexbor_encoding_single::{lxb_encoding_single_hash_ibm866, lxb_encoding_single_hash_iso_8859_10, lxb_encoding_single_hash_iso_8859_13, lxb_encoding_single_hash_iso_8859_14, lxb_encoding_single_hash_iso_8859_15, lxb_encoding_single_hash_iso_8859_16, lxb_encoding_single_hash_iso_8859_2, lxb_encoding_single_hash_iso_8859_3, lxb_encoding_single_hash_iso_8859_4, lxb_encoding_single_hash_iso_8859_5, lxb_encoding_single_hash_iso_8859_6, lxb_encoding_single_hash_iso_8859_7, lxb_encoding_single_hash_iso_8859_8, lxb_encoding_single_hash_koi8_r, lxb_encoding_single_hash_koi8_u, lxb_encoding_single_hash_macintosh, lxb_encoding_single_hash_windows_1250, lxb_encoding_single_hash_windows_1251, lxb_encoding_single_hash_windows_1252, lxb_encoding_single_hash_windows_1253, lxb_encoding_single_hash_windows_1254, lxb_encoding_single_hash_windows_1255, lxb_encoding_single_hash_windows_1256, lxb_encoding_single_hash_windows_1257, lxb_encoding_single_hash_windows_1258, lxb_encoding_single_hash_windows_874, lxb_encoding_single_hash_x_mac_cyrillic};
use php_c2rust_lexbor_encoding_multi::ext_lexbor_encoding_multi::{lxb_encoding_multi_iso_2022_jp_katakana_map, lxb_encoding_multi_big5_167_1106_map, lxb_encoding_multi_big5_8211_40882_map, lxb_encoding_multi_big5_64012_65518_map, lxb_encoding_multi_big5_131210_172369_map, lxb_encoding_multi_big5_194708_194727_map, lxb_encoding_multi_euc_kr_161_1106_map, lxb_encoding_multi_euc_kr_8213_13278_map, lxb_encoding_multi_euc_kr_19968_55204_map, lxb_encoding_multi_euc_kr_63744_65511_map, lxb_encoding_multi_gb18030_164_1106_map, lxb_encoding_multi_gb18030_7743_40892_map, lxb_encoding_multi_gb18030_57344_65510_map, lxb_encoding_multi_jis0208_167_1106_map, lxb_encoding_multi_jis0208_8208_13262_map, lxb_encoding_multi_jis0208_19968_40865_map, lxb_encoding_multi_jis0208_63785_65510_map};

pub type size_t = usize;
pub type __int8_t = i8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type int8_t = __int8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uintptr_t = usize;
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
pub type C2RustUnnamed_0 = ::core::ffi::c_int;
pub const LXB_ENCODING_ENCODE_SMALL_BUFFER: C2RustUnnamed_0 = -2;
pub const LXB_ENCODING_ENCODE_ERROR: C2RustUnnamed_0 = -1;
pub const LXB_ENCODING_ENCODE_OK: C2RustUnnamed_0 = 0;
pub type C2RustUnnamed_1 = ::core::ffi::c_uint;
pub const LXB_ENCODING_ENCODE_2022_JP_JIS0208: C2RustUnnamed_1 = 2;
pub const LXB_ENCODING_ENCODE_2022_JP_ROMAN: C2RustUnnamed_1 = 1;
pub const LXB_ENCODING_ENCODE_2022_JP_ASCII: C2RustUnnamed_1 = 0;
pub type lxb_encoding_ctx_utf_8_t = php_lexbor_layout::LxbEncodingCtxUtf8<lxb_char_t>;
pub type lxb_encoding_ctx_gb18030_t = php_lexbor_layout::LxbEncodingCtxGb18030<lxb_char_t>;
pub type lxb_encoding_ctx_euc_jp_t = php_lexbor_layout::LxbEncodingCtxEucJp<lxb_char_t>;
pub type lxb_encoding_ctx_2022_jp_t = php_lexbor_layout::LxbEncodingCtx2022Jp<lxb_char_t>;
pub type lxb_encoding_data = php_lexbor_layout::NominalLxbEncodingData2<C2RustUnnamed_2, lxb_char_t, lxb_codepoint_t, lxb_status_t>;
pub type lxb_encoding_decode_single_f = php_zend_layout::LxbEncodingDecodeSingleF<lxb_encoding_decode_t, lxb_char_t, lxb_codepoint_t>;
pub type lxb_encoding_decode_t = php_lexbor_layout::LxbEncodingDecode<C2RustUnnamed_2, lxb_encoding_data_t, lxb_codepoint_t, lxb_status_t>;
pub type C2RustUnnamed_2 = php_zend_layout::C2rustunnamed2V8<lxb_encoding_ctx_utf_8_t, lxb_encoding_ctx_gb18030_t, lxb_encoding_ctx_euc_jp_t, lxb_encoding_ctx_2022_jp_t>;
pub type lxb_encoding_data_t = lxb_encoding_data;
pub type lxb_encoding_encode_single_f = php_zend_layout::LxbEncodingEncodeSingleF<lxb_encoding_encode_t, lxb_char_t, lxb_codepoint_t>;
pub type lxb_encoding_encode_t = php_lexbor_layout::LxbEncodingEncode<lxb_encoding_data_t, lxb_char_t>;
pub type lxb_encoding_decode_f = php_zend_layout::LxbEncodingDecodeF<lxb_encoding_decode_t, lxb_char_t, lxb_status_t>;
pub type lxb_encoding_encode_f = php_zend_layout::LxbEncodingEncodeF<lxb_encoding_encode_t, lxb_codepoint_t, lxb_status_t>;
pub type lxb_encoding_range_index_t = php_lexbor_layout::LxbEncodingRangeIndex<lxb_codepoint_t>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_shs_hash_t {
    pub key: uint32_t,
    pub value: uint32_t,
    pub next: uint32_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const UINT16_MAX: ::core::ffi::c_int = 65535 as ::core::ffi::c_int;
#[inline]
fn lexbor_shs_hash_get_static(
    mut table: *const lexbor_shs_hash_t,
    table_size: size_t,
    key: uint32_t,
) -> *const lexbor_shs_hash_t {
    unsafe {
    let mut entry: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    entry = table
        .offset(
            (key as size_t).wrapping_rem(table_size).wrapping_add(1 as size_t) as isize,
        ) as *const lexbor_shs_hash_t;
    loop {
        if (*entry).key == key {
            return entry;
        }
        entry = table.offset((*entry).next as isize) as *const lexbor_shs_hash_t;
        if !(entry != table) {
            break;
        }
    }
    return ::core::ptr::null::<lexbor_shs_hash_t>();
    }
}
pub const LXB_ENCODING_RANGE_INDEX_GB18030_SIZE: ::core::ffi::c_int = 207
    as ::core::ffi::c_int;
#[inline]
fn lxb_encoding_multi_big5_index(mut cp: lxb_codepoint_t) -> uint16_t {
    if cp > 0x2f8a7 as lxb_codepoint_t {
        return UINT16_MAX as uint16_t;
    }
    if cp < 65518 as lxb_codepoint_t {
        if cp >= 167 as lxb_codepoint_t && cp < 1106 as lxb_codepoint_t {
            return lxb_encoding_multi_big5_167_1106_map[cp
                .wrapping_sub(167 as lxb_codepoint_t) as usize]
        } else if cp >= 8211 as lxb_codepoint_t {
            if cp < 40882 as lxb_codepoint_t {
                return lxb_encoding_multi_big5_8211_40882_map[cp
                    .wrapping_sub(8211 as lxb_codepoint_t) as usize]
            } else if cp >= 64012 as lxb_codepoint_t {
                return lxb_encoding_multi_big5_64012_65518_map[cp
                    .wrapping_sub(64012 as lxb_codepoint_t) as usize]
            }
        }
    } else if cp >= 131210 as lxb_codepoint_t {
        if cp < 172369 as lxb_codepoint_t {
            return lxb_encoding_multi_big5_131210_172369_map[cp
                .wrapping_sub(131210 as lxb_codepoint_t) as usize]
        } else if cp >= 194708 as lxb_codepoint_t {
            if cp < 194727 as lxb_codepoint_t {
                return lxb_encoding_multi_big5_194708_194727_map[cp
                    .wrapping_sub(194708 as lxb_codepoint_t) as usize];
            }
        }
    }
    return UINT16_MAX as uint16_t;
}
#[inline]
fn lxb_encoding_multi_euc_kr_index(
    mut cp: lxb_codepoint_t,
) -> uint16_t {
    if cp > 0xffe7 as lxb_codepoint_t {
        return UINT16_MAX as uint16_t;
    }
    if cp < 13278 as lxb_codepoint_t {
        if cp >= 161 as lxb_codepoint_t && cp < 1106 as lxb_codepoint_t {
            return lxb_encoding_multi_euc_kr_161_1106_map[cp
                .wrapping_sub(161 as lxb_codepoint_t) as usize]
        } else if cp >= 8213 as lxb_codepoint_t {
            return lxb_encoding_multi_euc_kr_8213_13278_map[cp
                .wrapping_sub(8213 as lxb_codepoint_t) as usize]
        }
    } else if cp >= 19968 as lxb_codepoint_t {
        if cp < 55204 as lxb_codepoint_t {
            return lxb_encoding_multi_euc_kr_19968_55204_map[cp
                .wrapping_sub(19968 as lxb_codepoint_t) as usize]
        } else if cp >= 63744 as lxb_codepoint_t {
            if cp < 65511 as lxb_codepoint_t {
                return lxb_encoding_multi_euc_kr_63744_65511_map[cp
                    .wrapping_sub(63744 as lxb_codepoint_t) as usize];
            }
        }
    }
    return UINT16_MAX as uint16_t;
}
#[inline]
fn lxb_encoding_multi_gb18030_index(
    mut cp: lxb_codepoint_t,
) -> uint16_t {
    if cp > 0xffe6 as lxb_codepoint_t {
        return UINT16_MAX as uint16_t;
    }
    if cp < 40892 as lxb_codepoint_t {
        if cp >= 164 as lxb_codepoint_t && cp < 1106 as lxb_codepoint_t {
            return lxb_encoding_multi_gb18030_164_1106_map[cp
                .wrapping_sub(164 as lxb_codepoint_t) as usize]
        } else if cp >= 7743 as lxb_codepoint_t {
            return lxb_encoding_multi_gb18030_7743_40892_map[cp
                .wrapping_sub(7743 as lxb_codepoint_t) as usize]
        }
    } else if cp >= 57344 as lxb_codepoint_t {
        if cp < 65510 as lxb_codepoint_t {
            return lxb_encoding_multi_gb18030_57344_65510_map[cp
                .wrapping_sub(57344 as lxb_codepoint_t) as usize];
        }
    }
    return UINT16_MAX as uint16_t;
}
#[inline]
fn lxb_encoding_multi_jis0208_index(
    mut cp: lxb_codepoint_t,
) -> uint16_t {
    if cp > 0xffe6 as lxb_codepoint_t {
        return UINT16_MAX as uint16_t;
    }
    if cp < 13262 as lxb_codepoint_t {
        if cp >= 167 as lxb_codepoint_t && cp < 1106 as lxb_codepoint_t {
            return lxb_encoding_multi_jis0208_167_1106_map[cp
                .wrapping_sub(167 as lxb_codepoint_t) as usize]
        } else if cp >= 8208 as lxb_codepoint_t {
            return lxb_encoding_multi_jis0208_8208_13262_map[cp
                .wrapping_sub(8208 as lxb_codepoint_t) as usize]
        }
    } else if cp >= 19968 as lxb_codepoint_t {
        if cp < 40865 as lxb_codepoint_t {
            return lxb_encoding_multi_jis0208_19968_40865_map[cp
                .wrapping_sub(19968 as lxb_codepoint_t) as usize]
        } else if cp >= 63785 as lxb_codepoint_t {
            if cp < 65510 as lxb_codepoint_t {
                return lxb_encoding_multi_jis0208_63785_65510_map[cp
                    .wrapping_sub(63785 as lxb_codepoint_t) as usize];
            }
        }
    }
    return UINT16_MAX as uint16_t;
}
#[no_mangle]
pub fn lxb_encoding_encode_default(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    {
    return lxb_encoding_encode_utf_8(ctx, cps, end);
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_auto(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    php_zend_helpers::ptr_write(cps, end);
    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
    }
#[no_mangle]
pub fn lxb_encoding_encode_undefined(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    php_zend_helpers::ptr_write(cps, end);
    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
    }
#[no_mangle]
pub fn lxb_encoding_encode_big5(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut index: uint16_t = 0;
    let mut cp: lxb_codepoint_t = 0;
    while *cps < end {
        cp = **cps;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh10 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh10 as isize) = cp as lxb_char_t;
        } else {
            index = lxb_encoding_multi_big5_index(cp);
            if index as ::core::ffi::c_int == UINT16_MAX {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used.wrapping_add(2 as size_t) > (*ctx).buffer_length {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh11 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh11 as isize) = (index
                    as ::core::ffi::c_int / 157 as ::core::ffi::c_int
                    + 0x81 as ::core::ffi::c_int) as lxb_char_t;
                if (index as ::core::ffi::c_int % 157 as ::core::ffi::c_int)
                    < 0x3f as ::core::ffi::c_int
                {
                    let fresh12 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh12 as isize) = (index
                        as ::core::ffi::c_int % 157 as ::core::ffi::c_int
                        + 0x40 as ::core::ffi::c_int) as lxb_char_t;
                } else {
                    let fresh13 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh13 as isize) = (index
                        as ::core::ffi::c_int % 157 as ::core::ffi::c_int
                        + 0x62 as ::core::ffi::c_int) as lxb_char_t;
                }
            }
        }
        *cps = (*cps).offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_euc_jp(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut index: uint16_t = 0;
    let mut cp: lxb_codepoint_t = 0;
    while *cps < end {
        cp = **cps;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh14 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh14 as isize) = cp as lxb_char_t;
        } else if cp == 0xa5 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh15 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh15 as isize) = 0x5c as ::core::ffi::c_int
                as lxb_char_t;
        } else if cp == 0x203e as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh16 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh16 as isize) = 0x7e as ::core::ffi::c_int
                as lxb_char_t;
        } else if cp.wrapping_sub(0xff61 as lxb_codepoint_t) as ::core::ffi::c_uint
            <= (0xff9f as ::core::ffi::c_int - 0xff61 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
        {
            if (*ctx).buffer_used.wrapping_add(2 as size_t) > (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh17 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh17 as isize) = 0x8e as lxb_char_t;
            let fresh18 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh18 as isize) = cp
                .wrapping_sub(0xff61 as lxb_codepoint_t)
                .wrapping_add(0xa1 as lxb_codepoint_t) as lxb_char_t;
        } else {
            if cp == 0x2212 as lxb_codepoint_t {
                cp = 0xff0d as lxb_codepoint_t;
            }
            index = lxb_encoding_multi_jis0208_index(cp);
            if index as ::core::ffi::c_int == UINT16_MAX {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used.wrapping_add(2 as size_t) > (*ctx).buffer_length {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh19 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh19 as isize) = (index
                    as ::core::ffi::c_int / 94 as ::core::ffi::c_int
                    + 0xa1 as ::core::ffi::c_int) as lxb_char_t;
                let fresh20 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh20 as isize) = (index
                    as ::core::ffi::c_int % 94 as ::core::ffi::c_int
                    + 0xa1 as ::core::ffi::c_int) as lxb_char_t;
            }
        }
        *cps = (*cps).offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_euc_kr(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut index: uint16_t = 0;
    let mut cp: lxb_codepoint_t = 0;
    while *cps < end {
        cp = **cps;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh21 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh21 as isize) = cp as lxb_char_t;
        } else {
            index = lxb_encoding_multi_euc_kr_index(cp);
            if index as ::core::ffi::c_int == UINT16_MAX {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used.wrapping_add(2 as size_t) > (*ctx).buffer_length {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh22 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh22 as isize) = (index
                    as ::core::ffi::c_int / 190 as ::core::ffi::c_int
                    + 0x81 as ::core::ffi::c_int) as lxb_char_t;
                let fresh23 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh23 as isize) = (index
                    as ::core::ffi::c_int % 190 as ::core::ffi::c_int
                    + 0x41 as ::core::ffi::c_int) as lxb_char_t;
            }
        }
        *cps = (*cps).offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_gbk(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut index: uint16_t = 0;
    let mut cp: lxb_codepoint_t = 0;
    while *cps < end {
        cp = **cps;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh24 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh24 as isize) = cp as lxb_char_t;
        } else if cp == 0xe5e5 as lxb_codepoint_t {
            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
            }
            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len) > (*ctx).buffer_length
            {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            memcpy(
                (*ctx).buffer_out.offset((*ctx).buffer_used as isize) as *mut lxb_char_t
                    as *mut ::core::ffi::c_void,
                (*ctx).replace_to as *const ::core::ffi::c_void,
                (*ctx).replace_len,
            );
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
        } else if cp == 0x20ac as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh25 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh25 as isize) = 0x80 as ::core::ffi::c_int
                as lxb_char_t;
        } else {
            index = lxb_encoding_multi_gb18030_index(cp);
            if index as ::core::ffi::c_int == UINT16_MAX {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used.wrapping_add(2 as size_t) > (*ctx).buffer_length {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh26 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh26 as isize) = (index
                    as ::core::ffi::c_int / 190 as ::core::ffi::c_int
                    + 0x81 as ::core::ffi::c_int) as lxb_char_t;
                if (index as ::core::ffi::c_int % 190 as ::core::ffi::c_int)
                    < 0x3f as ::core::ffi::c_int
                {
                    let fresh27 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh27 as isize) = (index
                        as ::core::ffi::c_int % 190 as ::core::ffi::c_int
                        + 0x40 as ::core::ffi::c_int) as lxb_char_t;
                } else {
                    let fresh28 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh28 as isize) = (index
                        as ::core::ffi::c_int % 190 as ::core::ffi::c_int
                        + 0x41 as ::core::ffi::c_int) as lxb_char_t;
                }
            }
        }
        *cps = (*cps).offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_ibm866(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh29 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh29 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_ibm866 as *const lexbor_shs_hash_t,
                344 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh30 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh30 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_2022_jp(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut current_block: u64;
    let mut size: int8_t = 0;
    let mut index: uint16_t = 0;
    let mut state: ::core::ffi::c_uint = 0;
    let mut cp: lxb_codepoint_t = 0;
    state = (*ctx).state;
    while *cps < end {
        size = 0 as int8_t;
        cp = **cps;
        loop {
            match (*ctx).state {
                0 => {
                    if cp == 0xe as lxb_codepoint_t || cp == 0xf as lxb_codepoint_t
                        || cp == 0x1b as lxb_codepoint_t
                    {
                        current_block = 2710691458507010783;
                        break;
                    }
                    if cp < 0x80 as lxb_codepoint_t {
                        if (*ctx).buffer_used == (*ctx).buffer_length {
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        let fresh31 = (*ctx).buffer_used;
                        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                        *(*ctx).buffer_out.offset(fresh31 as isize) = cp as lxb_char_t;
                        current_block = 14155750587950065367;
                        break;
                    } else if cp == 0xa5 as lxb_codepoint_t
                        || cp == 0x203e as lxb_codepoint_t
                    {
                        if (*ctx).buffer_used.wrapping_add(4 as size_t)
                            > (*ctx).buffer_length
                        {
                            current_block = 16037418230298753346;
                            break;
                        } else {
                            current_block = 8236137900636309791;
                            break;
                        }
                    }
                }
                1 => {
                    if cp == 0xe as lxb_codepoint_t || cp == 0xf as lxb_codepoint_t
                        || cp == 0x1b as lxb_codepoint_t
                    {
                        current_block = 2710691458507010783;
                        break;
                    }
                    if cp < 0x80 as lxb_codepoint_t {
                        match cp {
                            92 | 126 => {
                                current_block = 11932355480408055363;
                                break;
                            }
                            _ => {
                                current_block = 4153796685045562921;
                                break;
                            }
                        }
                    } else if cp == 0xa5 as lxb_codepoint_t {
                        if (*ctx).buffer_used == (*ctx).buffer_length {
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        let fresh34 = (*ctx).buffer_used;
                        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                        *(*ctx).buffer_out.offset(fresh34 as isize) = 0x5c
                            as ::core::ffi::c_int as lxb_char_t;
                        current_block = 14155750587950065367;
                        break;
                    } else if cp == 0x203e as lxb_codepoint_t {
                        if (*ctx).buffer_used == (*ctx).buffer_length {
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        let fresh35 = (*ctx).buffer_used;
                        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                        *(*ctx).buffer_out.offset(fresh35 as isize) = 0x7e
                            as ::core::ffi::c_int as lxb_char_t;
                        current_block = 14155750587950065367;
                        break;
                    }
                }
                2 => {
                    if cp < 0x80 as lxb_codepoint_t {
                        if (*ctx).buffer_used.wrapping_add(4 as size_t)
                            > (*ctx).buffer_length
                        {
                            current_block = 16037418230298753346;
                            break;
                        } else {
                            current_block = 14220266465818359136;
                            break;
                        }
                    } else if cp == 0xa5 as lxb_codepoint_t
                        || cp == 0x203e as lxb_codepoint_t
                    {
                        if (*ctx).buffer_used.wrapping_add(4 as size_t)
                            > (*ctx).buffer_length
                        {
                            current_block = 16037418230298753346;
                            break;
                        } else {
                            current_block = 9353995356876505083;
                            break;
                        }
                    }
                }
                _ => {}
            }
            if (*ctx).buffer_used.wrapping_add(2 as size_t) > (*ctx).buffer_length {
                current_block = 16037418230298753346;
                break;
            }
            if cp == 0x2212 as lxb_codepoint_t {
                cp = 0xff0d as lxb_codepoint_t;
            }
            if cp.wrapping_sub(0xff61 as lxb_codepoint_t) as ::core::ffi::c_uint
                <= (0xff9f as ::core::ffi::c_int - 0xff61 as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
            {
                cp = lxb_encoding_multi_iso_2022_jp_katakana_map[cp
                    .wrapping_sub(0xff61 as lxb_codepoint_t) as usize];
            }
            index = lxb_encoding_multi_jis0208_index(cp);
            if index as ::core::ffi::c_int == UINT16_MAX {
                current_block = 2710691458507010783;
                break;
            }
            if (*ctx).state
                != LXB_ENCODING_ENCODE_2022_JP_JIS0208 as ::core::ffi::c_int
                    as ::core::ffi::c_uint
            {
                if (*ctx).buffer_used.wrapping_add(3 as size_t) > (*ctx).buffer_length {
                    current_block = 16037418230298753346;
                    break;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    b"\x1B$B\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    3 as size_t,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(3 as size_t);
                (*ctx).state = LXB_ENCODING_ENCODE_2022_JP_JIS0208 as ::core::ffi::c_int
                    as ::core::ffi::c_uint;
                size = (size as ::core::ffi::c_int + 3 as ::core::ffi::c_int) as int8_t;
            } else {
                let fresh37 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh37 as isize) = (index
                    as ::core::ffi::c_int / 94 as ::core::ffi::c_int
                    + 0x21 as ::core::ffi::c_int) as lxb_char_t;
                let fresh38 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh38 as isize) = (index
                    as ::core::ffi::c_int % 94 as ::core::ffi::c_int
                    + 0x21 as ::core::ffi::c_int) as lxb_char_t;
                current_block = 14155750587950065367;
                break;
            }
        }
        match current_block {
            14220266465818359136 => {
                (*ctx).state = LXB_ENCODING_ENCODE_2022_JP_ASCII as ::core::ffi::c_int
                    as ::core::ffi::c_uint;
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    b"\x1B(B\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    3 as size_t,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(3 as size_t);
                let fresh36 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh36 as isize) = cp as lxb_char_t;
                current_block = 14155750587950065367;
            }
            9353995356876505083 => {
                (*ctx).state = LXB_ENCODING_ENCODE_2022_JP_ROMAN as ::core::ffi::c_int
                    as ::core::ffi::c_uint;
                if cp == 0xa5 as lxb_codepoint_t {
                    memcpy(
                        (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                            as *mut lxb_char_t as *mut ::core::ffi::c_void,
                        b"\x1B(J\\\0" as *const u8 as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        4 as size_t,
                    );
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(4 as size_t);
                } else {
                    memcpy(
                        (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                            as *mut lxb_char_t as *mut ::core::ffi::c_void,
                        b"\x1B(J~\0" as *const u8 as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        4 as size_t,
                    );
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(4 as size_t);
                }
                current_block = 14155750587950065367;
            }
            11932355480408055363 => {
                if (*ctx).buffer_used.wrapping_add(4 as size_t) > (*ctx).buffer_length {
                    current_block = 16037418230298753346;
                } else {
                    (*ctx).state = LXB_ENCODING_ENCODE_2022_JP_ASCII
                        as ::core::ffi::c_int as ::core::ffi::c_uint;
                    memcpy(
                        (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                            as *mut lxb_char_t as *mut ::core::ffi::c_void,
                        b"\x1B(B\0" as *const u8 as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        3 as size_t,
                    );
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(3 as size_t);
                    let fresh33 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh33 as isize) = cp as lxb_char_t;
                    current_block = 14155750587950065367;
                }
            }
            8236137900636309791 => {
                (*ctx).state = LXB_ENCODING_ENCODE_2022_JP_ROMAN as ::core::ffi::c_int
                    as ::core::ffi::c_uint;
                if cp == 0xa5 as lxb_codepoint_t {
                    memcpy(
                        (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                            as *mut lxb_char_t as *mut ::core::ffi::c_void,
                        b"\x1B(J\\\0" as *const u8 as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        4 as size_t,
                    );
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(4 as size_t);
                } else {
                    memcpy(
                        (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                            as *mut lxb_char_t as *mut ::core::ffi::c_void,
                        b"\x1B(J~\0" as *const u8 as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        4 as size_t,
                    );
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(4 as size_t);
                }
                current_block = 14155750587950065367;
            }
            2710691458507010783 => {
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_sub(size as size_t);
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
                current_block = 14155750587950065367;
            }
            4153796685045562921 => {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh32 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh32 as isize) = cp as lxb_char_t;
                current_block = 14155750587950065367;
            }
            _ => {}
        }
        match current_block {
            14155750587950065367 => {
                *cps = (*cps).offset(1);
            }
            _ => {
                (*ctx).state = state;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_sub(size as size_t);
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
        }
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub extern "C" fn lxb_encoding_encode_iso_2022_jp_eof(
    mut ctx: *mut lxb_encoding_encode_t,
) -> lxb_status_t {
    {
    if php_zend_helpers::ptr_mut_c(ctx).state
        != LXB_ENCODING_ENCODE_2022_JP_ASCII as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if php_zend_helpers::ptr_mut_c(ctx).buffer_used.wrapping_add(3 as size_t) > php_zend_helpers::ptr_mut_c(ctx).buffer_length {
            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
        }
        php_zend_helpers::c_memcpy(
            php_zend_helpers::ptr_mut_c(ctx).buffer_out.wrapping_offset(php_zend_helpers::ptr_mut_c(ctx).buffer_used as isize) as *mut lxb_char_t
                as *mut ::core::ffi::c_void,
            b"\x1B(B\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            3 as size_t,
        );
        php_zend_helpers::ptr_mut_c(ctx).buffer_used = php_zend_helpers::ptr_mut_c(ctx).buffer_used.wrapping_add(3 as size_t);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_10(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh39 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh39 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_iso_8859_10
                    as *const lexbor_shs_hash_t,
                343 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh40 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh40 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_13(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh41 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh41 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_iso_8859_13
                    as *const lexbor_shs_hash_t,
                345 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh42 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh42 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_14(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh43 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh43 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_iso_8859_14
                    as *const lexbor_shs_hash_t,
                407 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh44 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh44 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_15(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh45 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh45 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_iso_8859_15
                    as *const lexbor_shs_hash_t,
                344 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh46 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh46 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_16(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh47 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh47 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_iso_8859_16
                    as *const lexbor_shs_hash_t,
                413 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh48 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh48 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_2(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh49 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh49 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_iso_8859_2
                    as *const lexbor_shs_hash_t,
                368 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh50 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh50 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_3(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh51 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh51 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_iso_8859_3
                    as *const lexbor_shs_hash_t,
                343 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh52 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh52 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_4(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh53 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh53 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_iso_8859_4
                    as *const lexbor_shs_hash_t,
                343 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh54 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh54 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_5(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh55 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh55 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_iso_8859_5
                    as *const lexbor_shs_hash_t,
                343 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh56 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh56 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_6(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh57 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh57 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_iso_8859_6
                    as *const lexbor_shs_hash_t,
                343 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh58 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh58 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_7(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh59 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh59 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_iso_8859_7
                    as *const lexbor_shs_hash_t,
                344 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh60 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh60 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_8(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh61 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh61 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_iso_8859_8
                    as *const lexbor_shs_hash_t,
                347 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh62 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh62 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_8_i(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh63 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh63 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_iso_8859_8
                    as *const lexbor_shs_hash_t,
                347 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh64 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh64 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_koi8_r(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh65 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh65 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_koi8_r as *const lexbor_shs_hash_t,
                486 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh66 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh66 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_koi8_u(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh67 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh67 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_koi8_u as *const lexbor_shs_hash_t,
                380 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh68 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh68 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[inline]
fn lxb_encoding_encode_shift_jis_index(
    mut cp: lxb_codepoint_t,
) -> uint16_t {
    let mut index: uint16_t = 0;
    index = lxb_encoding_multi_jis0208_index(cp);
    return (if index as ::core::ffi::c_int - 8272 as ::core::ffi::c_int
        > 8835 as ::core::ffi::c_int - 8272 as ::core::ffi::c_int
    {
        UINT16_MAX
    } else {
        index as ::core::ffi::c_int
    }) as uint16_t;
}
#[no_mangle]
pub fn lxb_encoding_encode_shift_jis(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut index: uint16_t = 0;
    let mut lead: uint32_t = 0;
    let mut trail: uint32_t = 0;
    let mut cp: lxb_codepoint_t = 0;
    let mut current_block_43: u64;
    while *cps < end {
        cp = **cps;
        if cp <= 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh69 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh69 as isize) = cp as lxb_char_t;
        } else if cp.wrapping_sub(0xff61 as lxb_codepoint_t) as ::core::ffi::c_uint
            <= (0xff9f as ::core::ffi::c_int - 0xff61 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
        {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh70 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh70 as isize) = (cp as lxb_char_t
                as ::core::ffi::c_int - 0xff61 as ::core::ffi::c_int
                + 0xa1 as ::core::ffi::c_int) as lxb_char_t;
        } else {
            match cp {
                165 => {
                    if (*ctx).buffer_used == (*ctx).buffer_length {
                        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    let fresh71 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh71 as isize) = 0x5c
                        as ::core::ffi::c_int as lxb_char_t;
                    current_block_43 = 6239978542346980191;
                }
                8254 => {
                    if (*ctx).buffer_used == (*ctx).buffer_length {
                        return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                            as lxb_status_t;
                    }
                    let fresh72 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh72 as isize) = 0x7e
                        as ::core::ffi::c_int as lxb_char_t;
                    current_block_43 = 6239978542346980191;
                }
                8722 => {
                    cp = 0xff0d as lxb_codepoint_t;
                    current_block_43 = 15345278821338558188;
                }
                _ => {
                    current_block_43 = 15345278821338558188;
                }
            }
            match current_block_43 {
                6239978542346980191 => {}
                _ => {
                    index = lxb_encoding_encode_shift_jis_index(cp);
                    if index as ::core::ffi::c_int == UINT16_MAX {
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
                                as *mut lxb_char_t as *mut ::core::ffi::c_void,
                            (*ctx).replace_to as *const ::core::ffi::c_void,
                            (*ctx).replace_len,
                        );
                        (*ctx).buffer_used = (*ctx)
                            .buffer_used
                            .wrapping_add((*ctx).replace_len);
                    } else {
                        if (*ctx).buffer_used.wrapping_add(2 as size_t)
                            > (*ctx).buffer_length
                        {
                            return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int
                                as lxb_status_t;
                        }
                        lead = (index as ::core::ffi::c_int / 188 as ::core::ffi::c_int)
                            as uint32_t;
                        trail = (index as ::core::ffi::c_int % 188 as ::core::ffi::c_int)
                            as uint32_t;
                        let fresh73 = (*ctx).buffer_used;
                        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                        *(*ctx).buffer_out.offset(fresh73 as isize) = lead
                            .wrapping_add(
                                (if lead < 0x1f as uint32_t {
                                    0x81 as ::core::ffi::c_int
                                } else {
                                    0xc1 as ::core::ffi::c_int
                                }) as uint32_t,
                            ) as lxb_char_t;
                        let fresh74 = (*ctx).buffer_used;
                        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                        *(*ctx).buffer_out.offset(fresh74 as isize) = trail
                            .wrapping_add(
                                (if trail < 0x3f as uint32_t {
                                    0x40 as ::core::ffi::c_int
                                } else {
                                    0x41 as ::core::ffi::c_int
                                }) as uint32_t,
                            ) as lxb_char_t;
                    }
                }
            }
        }
        *cps = (*cps).offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[inline]
fn lxb_encoding_encode_utf_16_write(
    mut ctx: *mut lxb_encoding_encode_t,
    mut is_be: bool,
    mut cp: lxb_codepoint_t,
) {
    unsafe {
    if is_be {
        let fresh75 = (*ctx).buffer_used;
        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
        *(*ctx).buffer_out.wrapping_offset(fresh75 as isize) = (cp >> 8 as ::core::ffi::c_int)
            as lxb_char_t;
        let fresh76 = (*ctx).buffer_used;
        (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
        *(*ctx).buffer_out.wrapping_offset(fresh76 as isize) = (cp & 0xff as lxb_codepoint_t)
            as lxb_char_t;
        return;
    }
    let fresh77 = (*ctx).buffer_used;
    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
    *(*ctx).buffer_out.wrapping_offset(fresh77 as isize) = (cp & 0xff as lxb_codepoint_t)
        as lxb_char_t;
    let fresh78 = (*ctx).buffer_used;
    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
    *(*ctx).buffer_out.wrapping_offset(fresh78 as isize) = (cp >> 8 as ::core::ffi::c_int)
        as lxb_char_t;
    }
}
#[inline]
fn lxb_encoding_encode_utf_16(
    mut ctx: *mut lxb_encoding_encode_t,
    mut is_be: bool,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    while *cps < end {
        cp = **cps;
        if cp < 0x10000 as lxb_codepoint_t {
            if (*ctx).buffer_used.wrapping_add(2 as size_t) > (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as int8_t;
            }
            lxb_encoding_encode_utf_16_write(ctx, is_be, cp);
        } else {
            if (*ctx).buffer_used.wrapping_add(4 as size_t) > (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as int8_t;
            }
            cp = cp.wrapping_sub(0x10000 as lxb_codepoint_t);
            lxb_encoding_encode_utf_16_write(ctx, is_be, 0xd800 as lxb_codepoint_t | cp >> 0xa as ::core::ffi::c_int,);
            lxb_encoding_encode_utf_16_write(ctx, is_be, 0xdc00 as lxb_codepoint_t | cp & 0x3ff as lxb_codepoint_t);
        }
        *cps = (*cps).offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_utf_16be(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    return lxb_encoding_encode_utf_16(ctx, true_0 != 0, cps, end) as lxb_status_t;
    }
#[no_mangle]
pub fn lxb_encoding_encode_utf_16le(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    return lxb_encoding_encode_utf_16(ctx, false_0 != 0, cps, end) as lxb_status_t;
    }
#[no_mangle]
pub fn lxb_encoding_encode_utf_8(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used.wrapping_add(1 as size_t) > (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh0 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh0 as isize) = cp as lxb_char_t;
        } else if cp < 0x800 as lxb_codepoint_t {
            if (*ctx).buffer_used.wrapping_add(2 as size_t) > (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh1 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh1 as isize) = (0xc0 as lxb_codepoint_t
                | cp >> 6 as ::core::ffi::c_int) as lxb_char_t;
            let fresh2 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh2 as isize) = (0x80 as lxb_codepoint_t
                | cp & 0x3f as lxb_codepoint_t) as lxb_char_t;
        } else if cp < 0x10000 as lxb_codepoint_t {
            if (*ctx).buffer_used.wrapping_add(3 as size_t) > (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh3 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh3 as isize) = (0xe0 as lxb_codepoint_t
                | cp >> 12 as ::core::ffi::c_int) as lxb_char_t;
            let fresh4 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh4 as isize) = (0x80 as lxb_codepoint_t
                | cp >> 6 as ::core::ffi::c_int & 0x3f as lxb_codepoint_t) as lxb_char_t;
            let fresh5 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh5 as isize) = (0x80 as lxb_codepoint_t
                | cp & 0x3f as lxb_codepoint_t) as lxb_char_t;
        } else if cp < 0x110000 as lxb_codepoint_t {
            if (*ctx).buffer_used.wrapping_add(4 as size_t) > (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh6 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh6 as isize) = (0xf0 as lxb_codepoint_t
                | cp >> 18 as ::core::ffi::c_int) as lxb_char_t;
            let fresh7 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh7 as isize) = (0x80 as lxb_codepoint_t
                | cp >> 12 as ::core::ffi::c_int & 0x3f as lxb_codepoint_t)
                as lxb_char_t;
            let fresh8 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh8 as isize) = (0x80 as lxb_codepoint_t
                | cp >> 6 as ::core::ffi::c_int & 0x3f as lxb_codepoint_t) as lxb_char_t;
            let fresh9 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh9 as isize) = (0x80 as lxb_codepoint_t
                | cp & 0x3f as lxb_codepoint_t) as lxb_char_t;
        } else {
            *cps = p;
            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
            }
            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len) > (*ctx).buffer_length
            {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            memcpy(
                (*ctx).buffer_out.offset((*ctx).buffer_used as isize) as *mut lxb_char_t
                    as *mut ::core::ffi::c_void,
                (*ctx).replace_to as *const ::core::ffi::c_void,
                (*ctx).replace_len,
            );
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
        }
        p = p.offset(1);
    }
    *cps = p;
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[inline]
fn lxb_encoding_encode_gb18030_range(
    mut cp: lxb_codepoint_t,
) -> uint32_t {
    {
    let mut mid: size_t = 0;
    let mut left: size_t = 0;
    let mut right: size_t = 0;
    let mut range: *const lxb_encoding_range_index_t = ::core::ptr::null::<
        lxb_encoding_range_index_t,
    >();
    if cp == 0xe7c7 as lxb_codepoint_t {
        return 7457 as uint32_t;
    }
    left = 0 as size_t;
    right = LXB_ENCODING_RANGE_INDEX_GB18030_SIZE as size_t;
    range = &raw const lxb_encoding_range_index_gb18030
        as *const lxb_encoding_range_index_t;
    mid = 0 as size_t;
    while left < right {
        mid = left.wrapping_add(right.wrapping_sub(left).wrapping_div(2 as size_t));
        if php_zend_helpers::ptr_mut_c(range.wrapping_offset(mid as isize)).codepoint < cp {
            left = mid.wrapping_add(1 as size_t);
            if left < right && php_zend_helpers::ptr_mut_c(range.wrapping_offset(left as isize)).codepoint > cp {
                break;
            }
        } else {
            if !(php_zend_helpers::ptr_mut_c(range.wrapping_offset(mid as isize)).codepoint > cp) {
                break;
            }
            right = mid.wrapping_sub(1 as size_t);
            if !(php_zend_type_core::value_is_positive(right) && php_zend_helpers::ptr_mut_c(range.wrapping_offset(right as isize)).codepoint <= cp)
            {
                continue;
            }
            mid = right;
            break;
        }
    }
    return (php_zend_helpers::ptr_mut_c(range.wrapping_offset(mid as isize)).index as uint32_t)
        .wrapping_add(cp as uint32_t)
        .wrapping_sub(php_zend_helpers::ptr_mut_c(range.wrapping_offset(mid as isize)).codepoint as uint32_t);
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_gb18030(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut index: uint32_t = 0;
    let mut cp: lxb_codepoint_t = 0;
    while *cps < end {
        cp = **cps;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh79 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh79 as isize) = cp as lxb_char_t;
        } else if cp == 0xe5e5 as lxb_codepoint_t {
            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
            }
            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len) > (*ctx).buffer_length
            {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            memcpy(
                (*ctx).buffer_out.offset((*ctx).buffer_used as isize) as *mut lxb_char_t
                    as *mut ::core::ffi::c_void,
                (*ctx).replace_to as *const ::core::ffi::c_void,
                (*ctx).replace_len,
            );
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
        } else {
            index = lxb_encoding_multi_gb18030_index(cp) as uint32_t;
            if index != UINT16_MAX as uint32_t {
                if (*ctx).buffer_used.wrapping_add(2 as size_t) > (*ctx).buffer_length {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh80 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh80 as isize) = index
                    .wrapping_div(190 as uint32_t)
                    .wrapping_add(0x81 as uint32_t) as lxb_char_t;
                if index.wrapping_rem(190 as uint32_t) < 0x3f as uint32_t {
                    let fresh81 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh81 as isize) = index
                        .wrapping_rem(190 as uint32_t)
                        .wrapping_add(0x40 as uint32_t) as lxb_char_t;
                } else {
                    let fresh82 = (*ctx).buffer_used;
                    (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                    *(*ctx).buffer_out.offset(fresh82 as isize) = index
                        .wrapping_rem(190 as uint32_t)
                        .wrapping_add(0x41 as uint32_t) as lxb_char_t;
                }
            } else {
                if (*ctx).buffer_used.wrapping_add(4 as size_t) > (*ctx).buffer_length {
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                index = lxb_encoding_encode_gb18030_range(cp);
                let fresh83 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh83 as isize) = index
                    .wrapping_div(
                        (10 as ::core::ffi::c_int * 126 as ::core::ffi::c_int
                            * 10 as ::core::ffi::c_int) as uint32_t,
                    )
                    .wrapping_add(0x81 as uint32_t) as lxb_char_t;
                let fresh84 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh84 as isize) = index
                    .wrapping_rem(
                        (10 as ::core::ffi::c_int * 126 as ::core::ffi::c_int
                            * 10 as ::core::ffi::c_int) as uint32_t,
                    )
                    .wrapping_div(
                        (10 as ::core::ffi::c_int * 126 as ::core::ffi::c_int)
                            as uint32_t,
                    )
                    .wrapping_add(0x30 as uint32_t) as lxb_char_t;
                index = index
                    .wrapping_rem(
                        (10 as ::core::ffi::c_int * 126 as ::core::ffi::c_int
                            * 10 as ::core::ffi::c_int) as uint32_t,
                    )
                    .wrapping_rem(
                        (10 as ::core::ffi::c_int * 126 as ::core::ffi::c_int)
                            as uint32_t,
                    );
                let fresh85 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh85 as isize) = index
                    .wrapping_div(10 as uint32_t)
                    .wrapping_add(0x81 as uint32_t) as lxb_char_t;
                let fresh86 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh86 as isize) = index
                    .wrapping_rem(10 as uint32_t)
                    .wrapping_add(0x30 as uint32_t) as lxb_char_t;
            }
        }
        *cps = (*cps).offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_macintosh(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh87 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh87 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_macintosh
                    as *const lexbor_shs_hash_t,
                343 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh88 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh88 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_replacement(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    php_zend_helpers::ptr_write(cps, end);
    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
    }
#[no_mangle]
pub fn lxb_encoding_encode_windows_1250(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh89 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh89 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_windows_1250
                    as *const lexbor_shs_hash_t,
                432 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh90 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh90 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_windows_1251(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh91 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh91 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_windows_1251
                    as *const lexbor_shs_hash_t,
                362 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh92 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh92 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_windows_1252(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh93 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh93 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_windows_1252
                    as *const lexbor_shs_hash_t,
                373 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh94 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh94 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_windows_1253(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh95 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh95 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_windows_1253
                    as *const lexbor_shs_hash_t,
                354 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh96 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh96 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_windows_1254(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh97 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh97 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_windows_1254
                    as *const lexbor_shs_hash_t,
                354 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh98 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh98 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_windows_1255(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh99 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh99 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_windows_1255
                    as *const lexbor_shs_hash_t,
                467 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh100 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh100 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_windows_1256(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh101 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh101 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_windows_1256
                    as *const lexbor_shs_hash_t,
                343 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh102 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh102 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_windows_1257(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh103 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh103 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_windows_1257
                    as *const lexbor_shs_hash_t,
                355 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh104 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh104 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_windows_1258(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh105 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh105 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_windows_1258
                    as *const lexbor_shs_hash_t,
                405 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh106 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh106 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_windows_874(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh107 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh107 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_windows_874
                    as *const lexbor_shs_hash_t,
                359 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh108 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh108 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_x_mac_cyrillic(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    let mut p: *const lxb_codepoint_t = *cps;
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    while p < end {
        cp = *p;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                *cps = p;
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh109 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh109 as isize) = cp as lxb_char_t;
        } else {
            hash = lexbor_shs_hash_get_static(
                &raw const lxb_encoding_single_hash_x_mac_cyrillic
                    as *const lexbor_shs_hash_t,
                373 as size_t,
                cp as uint32_t,
            );
            if php_zend_type_core::ptr_is_absent(hash.is_null()) {
                if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                    *cps = p;
                    return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
                }
                if (*ctx).buffer_used.wrapping_add((*ctx).replace_len)
                    > (*ctx).buffer_length
                {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                memcpy(
                    (*ctx).buffer_out.offset((*ctx).buffer_used as isize)
                        as *mut lxb_char_t as *mut ::core::ffi::c_void,
                    (*ctx).replace_to as *const ::core::ffi::c_void,
                    (*ctx).replace_len,
                );
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
            } else {
                if (*ctx).buffer_used == (*ctx).buffer_length {
                    *cps = p;
                    return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
                }
                let fresh110 = (*ctx).buffer_used;
                (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
                *(*ctx).buffer_out.offset(fresh110 as isize) = (*hash).value as uintptr_t
                    as lxb_char_t;
            }
        }
        p = p.offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_x_user_defined(
    mut ctx: *mut lxb_encoding_encode_t,
    mut cps: *mut *const lxb_codepoint_t,
    mut end: *const lxb_codepoint_t,
) -> lxb_status_t {
    unsafe {
    let mut cp: lxb_codepoint_t = 0;
    while *cps < end {
        cp = **cps;
        if cp < 0x80 as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh111 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh111 as isize) = cp as lxb_char_t;
        } else if cp >= 0xf780 as lxb_codepoint_t && cp <= 0xf7ff as lxb_codepoint_t {
            if (*ctx).buffer_used == (*ctx).buffer_length {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            let fresh112 = (*ctx).buffer_used;
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add(1);
            *(*ctx).buffer_out.offset(fresh112 as isize) = cp
                .wrapping_sub(0xf780 as lxb_codepoint_t)
                .wrapping_add(0x80 as lxb_codepoint_t) as lxb_char_t;
        } else {
            if php_zend_type_core::ptr_is_absent((*ctx).replace_to.is_null()) {
                return LXB_STATUS_ERROR as ::core::ffi::c_int as lxb_status_t;
            }
            if (*ctx).buffer_used.wrapping_add((*ctx).replace_len) > (*ctx).buffer_length
            {
                return LXB_STATUS_SMALL_BUFFER as ::core::ffi::c_int as lxb_status_t;
            }
            memcpy(
                (*ctx).buffer_out.offset((*ctx).buffer_used as isize) as *mut lxb_char_t
                    as *mut ::core::ffi::c_void,
                (*ctx).replace_to as *const ::core::ffi::c_void,
                (*ctx).replace_len,
            );
            (*ctx).buffer_used = (*ctx).buffer_used.wrapping_add((*ctx).replace_len);
        }
        *cps = (*cps).offset(1);
    }
    return LXB_STATUS_OK as ::core::ffi::c_int as lxb_status_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_default_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    {
    return lxb_encoding_encode_utf_8_single(ctx, data, end, cp);
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_auto_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
}
#[no_mangle]
pub fn lxb_encoding_encode_undefined_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
}
#[no_mangle]
pub fn lxb_encoding_encode_big5_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    let mut index: uint16_t = 0;
    if cp < 0x80 as lxb_codepoint_t {
        let fresh123 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh123, cp as lxb_char_t);
        return 1 as int8_t;
    }
    index = lxb_encoding_multi_big5_index(cp);
    if index as ::core::ffi::c_int == UINT16_MAX {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    if php_zend_helpers::ptr_mut(data).wrapping_offset(2 as ::core::ffi::c_int as isize) > end as *mut lxb_char_t {
        return LXB_ENCODING_ENCODE_SMALL_BUFFER as ::core::ffi::c_int as int8_t;
    }
    let fresh124 = php_zend_helpers::ptr_read(data);
    php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
    php_zend_helpers::ptr_write(fresh124, (index as ::core::ffi::c_int / 157 as ::core::ffi::c_int
        + 0x81 as ::core::ffi::c_int) as lxb_char_t);
    if (index as ::core::ffi::c_int % 157 as ::core::ffi::c_int)
        < 0x3f as ::core::ffi::c_int
    {
        let fresh125 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh125, (index as ::core::ffi::c_int % 157 as ::core::ffi::c_int
            + 0x40 as ::core::ffi::c_int) as lxb_char_t);
    } else {
        let fresh126 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh126, (index as ::core::ffi::c_int % 157 as ::core::ffi::c_int
            + 0x62 as ::core::ffi::c_int) as lxb_char_t);
    }
    return 2 as int8_t;
    }
#[no_mangle]
pub fn lxb_encoding_encode_euc_jp_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    let mut index: uint16_t = 0;
    if cp < 0x80 as lxb_codepoint_t {
        let fresh127 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh127, cp as lxb_char_t);
        return 1 as int8_t;
    }
    if cp == 0xa5 as lxb_codepoint_t {
        let fresh128 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh128, 0x5c as lxb_char_t);
        return 1 as int8_t;
    }
    if cp == 0x203e as lxb_codepoint_t {
        let fresh129 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh129, 0x7e as lxb_char_t);
        return 1 as int8_t;
    }
    if php_zend_helpers::ptr_mut(data).wrapping_offset(2 as ::core::ffi::c_int as isize) > end as *mut lxb_char_t {
        return LXB_ENCODING_ENCODE_SMALL_BUFFER as ::core::ffi::c_int as int8_t;
    }
    if cp.wrapping_sub(0xff61 as lxb_codepoint_t) as ::core::ffi::c_uint
        <= (0xff9f as ::core::ffi::c_int - 0xff61 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
    {
        let fresh130 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh130, 0x8e as lxb_char_t);
        let fresh131 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh131, cp
            .wrapping_sub(0xff61 as lxb_codepoint_t)
            .wrapping_add(0xa1 as lxb_codepoint_t) as lxb_char_t);
        return 2 as int8_t;
    }
    if cp == 0x2212 as lxb_codepoint_t {
        cp = 0xff0d as lxb_codepoint_t;
    }
    index = lxb_encoding_multi_jis0208_index(cp);
    if index as ::core::ffi::c_int == UINT16_MAX {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh132 = php_zend_helpers::ptr_read(data);
    php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
    php_zend_helpers::ptr_write(fresh132, (index as ::core::ffi::c_int / 94 as ::core::ffi::c_int
        + 0xa1 as ::core::ffi::c_int) as lxb_char_t);
    let fresh133 = php_zend_helpers::ptr_read(data);
    php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
    php_zend_helpers::ptr_write(fresh133, (index as ::core::ffi::c_int % 94 as ::core::ffi::c_int
        + 0xa1 as ::core::ffi::c_int) as lxb_char_t);
    return 2 as int8_t;
    }
#[no_mangle]
pub fn lxb_encoding_encode_euc_kr_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    let mut index: uint16_t = 0;
    if cp < 0x80 as lxb_codepoint_t {
        let fresh134 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh134, cp as lxb_char_t);
        return 1 as int8_t;
    }
    if php_zend_helpers::ptr_mut(data).wrapping_offset(2 as ::core::ffi::c_int as isize) > end as *mut lxb_char_t {
        return LXB_ENCODING_ENCODE_SMALL_BUFFER as ::core::ffi::c_int as int8_t;
    }
    index = lxb_encoding_multi_euc_kr_index(cp);
    if index as ::core::ffi::c_int == UINT16_MAX {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh135 = php_zend_helpers::ptr_read(data);
    php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
    php_zend_helpers::ptr_write(fresh135, (index as ::core::ffi::c_int / 190 as ::core::ffi::c_int
        + 0x81 as ::core::ffi::c_int) as lxb_char_t);
    let fresh136 = php_zend_helpers::ptr_read(data);
    php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
    php_zend_helpers::ptr_write(fresh136, (index as ::core::ffi::c_int % 190 as ::core::ffi::c_int
        + 0x41 as ::core::ffi::c_int) as lxb_char_t);
    return 2 as int8_t;
    }
#[no_mangle]
pub fn lxb_encoding_encode_gbk_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    let mut index: uint16_t = 0;
    if cp < 0x80 as lxb_codepoint_t {
        let fresh137 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh137, cp as lxb_char_t);
        return 1 as int8_t;
    }
    if cp == 0xe5e5 as lxb_codepoint_t {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    if cp == 0x20ac as lxb_codepoint_t {
        let fresh138 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh138, 0x80 as lxb_char_t);
        return 1 as int8_t;
    }
    index = lxb_encoding_multi_gb18030_index(cp);
    if index as ::core::ffi::c_int != UINT16_MAX {
        if php_zend_helpers::ptr_mut(data).wrapping_offset(2 as ::core::ffi::c_int as isize) > end as *mut lxb_char_t {
            return LXB_ENCODING_ENCODE_SMALL_BUFFER as ::core::ffi::c_int as int8_t;
        }
        let fresh139 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh139, (index as ::core::ffi::c_int / 190 as ::core::ffi::c_int
            + 0x81 as ::core::ffi::c_int) as lxb_char_t);
        if (index as ::core::ffi::c_int % 190 as ::core::ffi::c_int)
            < 0x3f as ::core::ffi::c_int
        {
            let fresh140 = php_zend_helpers::ptr_read(data);
            php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
            php_zend_helpers::ptr_write(fresh140, (index as ::core::ffi::c_int % 190 as ::core::ffi::c_int
                + 0x40 as ::core::ffi::c_int) as lxb_char_t);
        } else {
            let fresh141 = php_zend_helpers::ptr_read(data);
            php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
            php_zend_helpers::ptr_write(fresh141, (index as ::core::ffi::c_int % 190 as ::core::ffi::c_int
                + 0x41 as ::core::ffi::c_int) as lxb_char_t);
        }
        return 2 as int8_t;
    }
    return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
#[no_mangle]
pub fn lxb_encoding_encode_ibm866_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh142 = *data;
        *data = (*data).offset(1);
        *fresh142 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_ibm866 as *const lexbor_shs_hash_t,
        344 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh143 = *data;
    *data = (*data).offset(1);
    *fresh143 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_2022_jp_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut current_block: u64;
    let mut size: int8_t = 0;
    let mut index: uint16_t = 0;
    let mut state: ::core::ffi::c_uint = 0;
    size = 0 as int8_t;
    state = (*ctx).state;
    loop {
        match (*ctx).state {
            0 => {
                if cp == 0xe as lxb_codepoint_t || cp == 0xf as lxb_codepoint_t
                    || cp == 0x1b as lxb_codepoint_t
                {
                    current_block = 17674935333265376570;
                    break;
                }
                if cp < 0x80 as lxb_codepoint_t {
                    let fresh144 = *data;
                    *data = (*data).offset(1);
                    *fresh144 = cp as lxb_char_t;
                    return (size as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        as int8_t;
                }
                if cp == 0xa5 as lxb_codepoint_t || cp == 0x203e as lxb_codepoint_t {
                    if (*data).offset(4 as ::core::ffi::c_int as isize)
                        > end as *mut lxb_char_t
                    {
                        current_block = 16441889535347948003;
                        break;
                    } else {
                        current_block = 3276175668257526147;
                        break;
                    }
                }
            }
            1 => {
                if cp == 0xe as lxb_codepoint_t || cp == 0xf as lxb_codepoint_t
                    || cp == 0x1b as lxb_codepoint_t
                {
                    current_block = 17674935333265376570;
                    break;
                }
                if cp < 0x80 as lxb_codepoint_t {
                    match cp {
                        92 | 126 => {}
                        _ => {
                            let fresh145 = *data;
                            *data = (*data).offset(1);
                            *fresh145 = cp as lxb_char_t;
                            return (size as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                as int8_t;
                        }
                    }
                    if (*data).offset(4 as ::core::ffi::c_int as isize)
                        > end as *mut lxb_char_t
                    {
                        current_block = 16441889535347948003;
                        break;
                    } else {
                        current_block = 5634871135123216486;
                        break;
                    }
                } else if cp == 0xa5 as lxb_codepoint_t {
                    let fresh147 = *data;
                    *data = (*data).offset(1);
                    *fresh147 = 0x5c as lxb_char_t;
                    return (size as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        as int8_t;
                } else if cp == 0x203e as lxb_codepoint_t {
                    let fresh148 = *data;
                    *data = (*data).offset(1);
                    *fresh148 = 0x7e as lxb_char_t;
                    return (size as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        as int8_t;
                }
            }
            2 => {
                if cp < 0x80 as lxb_codepoint_t {
                    if (*data).offset(4 as ::core::ffi::c_int as isize)
                        > end as *mut lxb_char_t
                    {
                        current_block = 16441889535347948003;
                        break;
                    } else {
                        current_block = 9853141518545631134;
                        break;
                    }
                } else if cp == 0xa5 as lxb_codepoint_t
                    || cp == 0x203e as lxb_codepoint_t
                {
                    if (*data).offset(4 as ::core::ffi::c_int as isize)
                        > end as *mut lxb_char_t
                    {
                        current_block = 16441889535347948003;
                        break;
                    } else {
                        current_block = 6450597802325118133;
                        break;
                    }
                }
            }
            _ => {}
        }
        if (*data).offset(2 as ::core::ffi::c_int as isize) > end as *mut lxb_char_t {
            current_block = 16441889535347948003;
            break;
        }
        if cp == 0x2212 as lxb_codepoint_t {
            cp = 0xff0d as lxb_codepoint_t;
        }
        if cp.wrapping_sub(0xff61 as lxb_codepoint_t) as ::core::ffi::c_uint
            <= (0xff9f as ::core::ffi::c_int - 0xff61 as ::core::ffi::c_int)
                as ::core::ffi::c_uint
        {
            cp = lxb_encoding_multi_iso_2022_jp_katakana_map[cp
                .wrapping_sub(0xff61 as lxb_codepoint_t) as usize];
        }
        index = lxb_encoding_multi_jis0208_index(cp);
        if index as ::core::ffi::c_int == UINT16_MAX {
            current_block = 17674935333265376570;
            break;
        }
        if (*ctx).state
            != LXB_ENCODING_ENCODE_2022_JP_JIS0208 as ::core::ffi::c_int
                as ::core::ffi::c_uint
        {
            if (*data).offset(3 as ::core::ffi::c_int as isize) > end as *mut lxb_char_t
            {
                current_block = 16441889535347948003;
                break;
            }
            memcpy(
                *data as *mut ::core::ffi::c_void,
                b"\x1B$B\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                3 as size_t,
            );
            *data = (*data).offset(3 as ::core::ffi::c_int as isize);
            (*ctx).state = LXB_ENCODING_ENCODE_2022_JP_JIS0208 as ::core::ffi::c_int
                as ::core::ffi::c_uint;
            size = (size as ::core::ffi::c_int + 3 as ::core::ffi::c_int) as int8_t;
        } else {
            let fresh150 = *data;
            *data = (*data).offset(1);
            *fresh150 = (index as ::core::ffi::c_int / 94 as ::core::ffi::c_int
                + 0x21 as ::core::ffi::c_int) as lxb_char_t;
            let fresh151 = *data;
            *data = (*data).offset(1);
            *fresh151 = (index as ::core::ffi::c_int % 94 as ::core::ffi::c_int
                + 0x21 as ::core::ffi::c_int) as lxb_char_t;
            return (size as ::core::ffi::c_int + 2 as ::core::ffi::c_int) as int8_t;
        }
    }
    match current_block {
        17674935333265376570 => {
            *data = (*data).offset(-(size as ::core::ffi::c_int as isize));
            return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
        }
        9853141518545631134 => {
            (*ctx).state = LXB_ENCODING_ENCODE_2022_JP_ASCII as ::core::ffi::c_int
                as ::core::ffi::c_uint;
            memcpy(
                *data as *mut ::core::ffi::c_void,
                b"\x1B(B\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                3 as size_t,
            );
            *data = (*data).offset(3 as ::core::ffi::c_int as isize);
            let fresh149 = *data;
            *data = (*data).offset(1);
            *fresh149 = cp as lxb_char_t;
            return (size as ::core::ffi::c_int + 4 as ::core::ffi::c_int) as int8_t;
        }
        5634871135123216486 => {
            (*ctx).state = LXB_ENCODING_ENCODE_2022_JP_ASCII as ::core::ffi::c_int
                as ::core::ffi::c_uint;
            memcpy(
                *data as *mut ::core::ffi::c_void,
                b"\x1B(B\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                3 as size_t,
            );
            *data = (*data).offset(3 as ::core::ffi::c_int as isize);
            let fresh146 = *data;
            *data = (*data).offset(1);
            *fresh146 = cp as lxb_char_t;
            return (size as ::core::ffi::c_int + 4 as ::core::ffi::c_int) as int8_t;
        }
        3276175668257526147 => {
            (*ctx).state = LXB_ENCODING_ENCODE_2022_JP_ROMAN as ::core::ffi::c_int
                as ::core::ffi::c_uint;
            if cp == 0xa5 as lxb_codepoint_t {
                memcpy(
                    *data as *mut ::core::ffi::c_void,
                    b"\x1B(J\\\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    4 as size_t,
                );
                *data = (*data).offset(4 as ::core::ffi::c_int as isize);
                return (size as ::core::ffi::c_int + 4 as ::core::ffi::c_int) as int8_t;
            }
            memcpy(
                *data as *mut ::core::ffi::c_void,
                b"\x1B(J~\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                4 as size_t,
            );
            *data = (*data).offset(4 as ::core::ffi::c_int as isize);
            return (size as ::core::ffi::c_int + 4 as ::core::ffi::c_int) as int8_t;
        }
        16441889535347948003 => {
            (*ctx).state = state;
            *data = (*data).offset(-(size as ::core::ffi::c_int as isize));
            return LXB_ENCODING_ENCODE_SMALL_BUFFER as ::core::ffi::c_int as int8_t;
        }
        _ => {
            (*ctx).state = LXB_ENCODING_ENCODE_2022_JP_ROMAN as ::core::ffi::c_int
                as ::core::ffi::c_uint;
            if cp == 0xa5 as lxb_codepoint_t {
                memcpy(
                    *data as *mut ::core::ffi::c_void,
                    b"\x1B(J\\\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    4 as size_t,
                );
                *data = (*data).offset(4 as ::core::ffi::c_int as isize);
                return (size as ::core::ffi::c_int + 4 as ::core::ffi::c_int) as int8_t;
            }
            memcpy(
                *data as *mut ::core::ffi::c_void,
                b"\x1B(J~\0" as *const u8 as *const ::core::ffi::c_char
                    as *const ::core::ffi::c_void,
                4 as size_t,
            );
            *data = (*data).offset(4 as ::core::ffi::c_int as isize);
            return (size as ::core::ffi::c_int + 4 as ::core::ffi::c_int) as int8_t;
        }
    };
    }
}
#[no_mangle]
pub extern "C" fn lxb_encoding_encode_iso_2022_jp_eof_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
) -> int8_t {
    unsafe {
    if (*ctx).state
        != LXB_ENCODING_ENCODE_2022_JP_ASCII as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*data).offset(3 as ::core::ffi::c_int as isize) > end as *mut lxb_char_t {
            return LXB_ENCODING_ENCODE_SMALL_BUFFER as ::core::ffi::c_int as int8_t;
        }
        memcpy(
            *data as *mut ::core::ffi::c_void,
            b"\x1B(B\0" as *const u8 as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            3 as size_t,
        );
        *data = (*data).offset(3 as ::core::ffi::c_int as isize);
        (*ctx).state = LXB_ENCODING_ENCODE_2022_JP_ASCII as ::core::ffi::c_int
            as ::core::ffi::c_uint;
        return 3 as int8_t;
    }
    return 0 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_10_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh152 = *data;
        *data = (*data).offset(1);
        *fresh152 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_iso_8859_10 as *const lexbor_shs_hash_t,
        343 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh153 = *data;
    *data = (*data).offset(1);
    *fresh153 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_13_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh154 = *data;
        *data = (*data).offset(1);
        *fresh154 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_iso_8859_13 as *const lexbor_shs_hash_t,
        345 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh155 = *data;
    *data = (*data).offset(1);
    *fresh155 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_14_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh156 = *data;
        *data = (*data).offset(1);
        *fresh156 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_iso_8859_14 as *const lexbor_shs_hash_t,
        407 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh157 = *data;
    *data = (*data).offset(1);
    *fresh157 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_15_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh158 = *data;
        *data = (*data).offset(1);
        *fresh158 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_iso_8859_15 as *const lexbor_shs_hash_t,
        344 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh159 = *data;
    *data = (*data).offset(1);
    *fresh159 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_16_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh160 = *data;
        *data = (*data).offset(1);
        *fresh160 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_iso_8859_16 as *const lexbor_shs_hash_t,
        413 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh161 = *data;
    *data = (*data).offset(1);
    *fresh161 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_2_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh162 = *data;
        *data = (*data).offset(1);
        *fresh162 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_iso_8859_2 as *const lexbor_shs_hash_t,
        368 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh163 = *data;
    *data = (*data).offset(1);
    *fresh163 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_3_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh164 = *data;
        *data = (*data).offset(1);
        *fresh164 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_iso_8859_3 as *const lexbor_shs_hash_t,
        343 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh165 = *data;
    *data = (*data).offset(1);
    *fresh165 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_4_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh166 = *data;
        *data = (*data).offset(1);
        *fresh166 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_iso_8859_4 as *const lexbor_shs_hash_t,
        343 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh167 = *data;
    *data = (*data).offset(1);
    *fresh167 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_5_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh168 = *data;
        *data = (*data).offset(1);
        *fresh168 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_iso_8859_5 as *const lexbor_shs_hash_t,
        343 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh169 = *data;
    *data = (*data).offset(1);
    *fresh169 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_6_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh170 = *data;
        *data = (*data).offset(1);
        *fresh170 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_iso_8859_6 as *const lexbor_shs_hash_t,
        343 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh171 = *data;
    *data = (*data).offset(1);
    *fresh171 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_7_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh172 = *data;
        *data = (*data).offset(1);
        *fresh172 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_iso_8859_7 as *const lexbor_shs_hash_t,
        344 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh173 = *data;
    *data = (*data).offset(1);
    *fresh173 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_8_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh174 = *data;
        *data = (*data).offset(1);
        *fresh174 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_iso_8859_8 as *const lexbor_shs_hash_t,
        347 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh175 = *data;
    *data = (*data).offset(1);
    *fresh175 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_iso_8859_8_i_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh176 = *data;
        *data = (*data).offset(1);
        *fresh176 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_iso_8859_8 as *const lexbor_shs_hash_t,
        347 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh177 = *data;
    *data = (*data).offset(1);
    *fresh177 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_koi8_r_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh178 = *data;
        *data = (*data).offset(1);
        *fresh178 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_koi8_r as *const lexbor_shs_hash_t,
        486 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh179 = *data;
    *data = (*data).offset(1);
    *fresh179 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_koi8_u_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh180 = *data;
        *data = (*data).offset(1);
        *fresh180 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_koi8_u as *const lexbor_shs_hash_t,
        380 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh181 = *data;
    *data = (*data).offset(1);
    *fresh181 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_shift_jis_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    let mut index: uint16_t = 0;
    let mut lead: uint32_t = 0;
    let mut trail: uint32_t = 0;
    if cp <= 0x80 as lxb_codepoint_t {
        let fresh182 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh182, cp as lxb_char_t);
        return 1 as int8_t;
    }
    if cp.wrapping_sub(0xff61 as lxb_codepoint_t) as ::core::ffi::c_uint
        <= (0xff9f as ::core::ffi::c_int - 0xff61 as ::core::ffi::c_int)
            as ::core::ffi::c_uint
    {
        let fresh183 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh183, cp
            .wrapping_sub(0xff61 as lxb_codepoint_t)
            .wrapping_add(0xa1 as lxb_codepoint_t) as lxb_char_t);
        return 1 as int8_t;
    }
    match cp {
        165 => {
            let fresh184 = php_zend_helpers::ptr_read(data);
            php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
            php_zend_helpers::ptr_write(fresh184, 0x5c as lxb_char_t);
            return 1 as int8_t;
        }
        8254 => {
            let fresh185 = php_zend_helpers::ptr_read(data);
            php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
            php_zend_helpers::ptr_write(fresh185, 0x7e as lxb_char_t);
            return 1 as int8_t;
        }
        8722 => {
            cp = 0xff0d as lxb_codepoint_t;
        }
        _ => {}
    }
    index = lxb_encoding_encode_shift_jis_index(cp);
    if index as ::core::ffi::c_int == UINT16_MAX {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    if php_zend_helpers::ptr_mut(data).wrapping_offset(2 as ::core::ffi::c_int as isize) > end as *mut lxb_char_t {
        return LXB_ENCODING_ENCODE_SMALL_BUFFER as ::core::ffi::c_int as int8_t;
    }
    lead = (index as ::core::ffi::c_int / 188 as ::core::ffi::c_int) as uint32_t;
    trail = (index as ::core::ffi::c_int % 188 as ::core::ffi::c_int) as uint32_t;
    let fresh186 = php_zend_helpers::ptr_read(data);
    php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
    php_zend_helpers::ptr_write(fresh186, lead
        .wrapping_add(
            (if lead < 0x1f as uint32_t {
                0x81 as ::core::ffi::c_int
            } else {
                0xc1 as ::core::ffi::c_int
            }) as uint32_t,
        ) as lxb_char_t);
    let fresh187 = php_zend_helpers::ptr_read(data);
    php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
    php_zend_helpers::ptr_write(fresh187, trail
        .wrapping_add(
            (if trail < 0x3f as uint32_t {
                0x40 as ::core::ffi::c_int
            } else {
                0x41 as ::core::ffi::c_int
            }) as uint32_t,
        ) as lxb_char_t);
    return 2 as int8_t;
    }
#[inline]
fn lxb_encoding_encode_utf_16_write_single(
    mut is_be: bool,
    mut data: *mut *mut lxb_char_t,
    mut cp: lxb_codepoint_t,
) {
    if is_be {
        let fresh188 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh188, (cp >> 8 as ::core::ffi::c_int) as lxb_char_t);
        let fresh189 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh189, (cp & 0xff as lxb_codepoint_t) as lxb_char_t);
        return;
    }
    let fresh190 = php_zend_helpers::ptr_read(data);
    php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
    php_zend_helpers::ptr_write(fresh190, (cp & 0xff as lxb_codepoint_t) as lxb_char_t);
    let fresh191 = php_zend_helpers::ptr_read(data);
    php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
    php_zend_helpers::ptr_write(fresh191, (cp >> 8 as ::core::ffi::c_int) as lxb_char_t);
    }
#[inline]
fn lxb_encoding_encode_utf_16_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut is_be: bool,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    if php_zend_helpers::ptr_mut(data).wrapping_offset(2 as ::core::ffi::c_int as isize) > end as *mut lxb_char_t {
        return LXB_ENCODING_ENCODE_SMALL_BUFFER as ::core::ffi::c_int as int8_t;
    }
    if cp < 0x10000 as lxb_codepoint_t {
        lxb_encoding_encode_utf_16_write_single(is_be, data, cp);
        return 2 as int8_t;
    }
    if php_zend_helpers::ptr_mut(data).wrapping_offset(4 as ::core::ffi::c_int as isize) > end as *mut lxb_char_t {
        return LXB_ENCODING_ENCODE_SMALL_BUFFER as ::core::ffi::c_int as int8_t;
    }
    cp = cp.wrapping_sub(0x10000 as lxb_codepoint_t);
    lxb_encoding_encode_utf_16_write_single(is_be, data, 0xd800 as lxb_codepoint_t | cp >> 0xa as ::core::ffi::c_int,);
    lxb_encoding_encode_utf_16_write_single(is_be, data, 0xdc00 as lxb_codepoint_t | cp & 0x3ff as lxb_codepoint_t);
    return 4 as int8_t;
    }
#[no_mangle]
pub fn lxb_encoding_encode_utf_16be_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    return lxb_encoding_encode_utf_16_single(ctx, true_0 != 0, data, end, cp);
    }
#[no_mangle]
pub fn lxb_encoding_encode_utf_16le_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    return lxb_encoding_encode_utf_16_single(ctx, false_0 != 0, data, end, cp);
    }
#[no_mangle]
pub fn lxb_encoding_encode_utf_8_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    if cp < 0x80 as lxb_codepoint_t {
        let fresh113 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh113, cp as lxb_char_t);
        return 1 as int8_t;
    }
    if cp < 0x800 as lxb_codepoint_t {
        if php_zend_helpers::ptr_mut(data).wrapping_offset(2 as ::core::ffi::c_int as isize) > end as *mut lxb_char_t {
            return LXB_ENCODING_ENCODE_SMALL_BUFFER as ::core::ffi::c_int as int8_t;
        }
        let fresh114 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh114, (0xc0 as lxb_codepoint_t | cp >> 6 as ::core::ffi::c_int)
            as lxb_char_t);
        let fresh115 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh115, (0x80 as lxb_codepoint_t | cp & 0x3f as lxb_codepoint_t)
            as lxb_char_t);
        return 2 as int8_t;
    }
    if cp < 0x10000 as lxb_codepoint_t {
        if php_zend_helpers::ptr_mut(data).wrapping_offset(3 as ::core::ffi::c_int as isize) > end as *mut lxb_char_t {
            return LXB_ENCODING_ENCODE_SMALL_BUFFER as ::core::ffi::c_int as int8_t;
        }
        let fresh116 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh116, (0xe0 as lxb_codepoint_t | cp >> 12 as ::core::ffi::c_int)
            as lxb_char_t);
        let fresh117 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh117, (0x80 as lxb_codepoint_t
            | cp >> 6 as ::core::ffi::c_int & 0x3f as lxb_codepoint_t) as lxb_char_t);
        let fresh118 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh118, (0x80 as lxb_codepoint_t | cp & 0x3f as lxb_codepoint_t)
            as lxb_char_t);
        return 3 as int8_t;
    }
    if cp < 0x110000 as lxb_codepoint_t {
        if php_zend_helpers::ptr_mut(data).wrapping_offset(4 as ::core::ffi::c_int as isize) > end as *mut lxb_char_t {
            return LXB_ENCODING_ENCODE_SMALL_BUFFER as ::core::ffi::c_int as int8_t;
        }
        let fresh119 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh119, (0xf0 as lxb_codepoint_t | cp >> 18 as ::core::ffi::c_int)
            as lxb_char_t);
        let fresh120 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh120, (0x80 as lxb_codepoint_t
            | cp >> 12 as ::core::ffi::c_int & 0x3f as lxb_codepoint_t) as lxb_char_t);
        let fresh121 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh121, (0x80 as lxb_codepoint_t
            | cp >> 6 as ::core::ffi::c_int & 0x3f as lxb_codepoint_t) as lxb_char_t);
        let fresh122 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh122, (0x80 as lxb_codepoint_t | cp & 0x3f as lxb_codepoint_t)
            as lxb_char_t);
        return 4 as int8_t;
    }
    return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
pub fn lxb_encoding_encode_utf_8_length(
    mut cp: lxb_codepoint_t,
) -> int8_t {
    return crate::lexbor_core::encode_utf8_length(cp);
}
#[no_mangle]
pub fn lxb_encoding_encode_gb18030_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    let mut index: uint32_t = 0;
    if cp < 0x80 as lxb_codepoint_t {
        let fresh192 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh192, cp as lxb_char_t);
        return 1 as int8_t;
    }
    if cp == 0xe5e5 as lxb_codepoint_t {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    index = lxb_encoding_multi_gb18030_index(cp) as uint32_t;
    if index != UINT16_MAX as uint32_t {
        if php_zend_helpers::ptr_mut(data).wrapping_offset(2 as ::core::ffi::c_int as isize) > end as *mut lxb_char_t {
            return LXB_ENCODING_ENCODE_SMALL_BUFFER as ::core::ffi::c_int as int8_t;
        }
        let fresh193 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh193, index.wrapping_div(190 as uint32_t).wrapping_add(0x81 as uint32_t)
            as lxb_char_t);
        if index.wrapping_rem(190 as uint32_t) < 0x3f as uint32_t {
            let fresh194 = php_zend_helpers::ptr_read(data);
            php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
            php_zend_helpers::ptr_write(fresh194, index
                .wrapping_rem(190 as uint32_t)
                .wrapping_add(0x40 as uint32_t) as lxb_char_t);
        } else {
            let fresh195 = php_zend_helpers::ptr_read(data);
            php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
            php_zend_helpers::ptr_write(fresh195, index
                .wrapping_rem(190 as uint32_t)
                .wrapping_add(0x41 as uint32_t) as lxb_char_t);
        }
        return 2 as int8_t;
    }
    if php_zend_helpers::ptr_mut(data).wrapping_offset(4 as ::core::ffi::c_int as isize) > end as *mut lxb_char_t {
        return LXB_ENCODING_ENCODE_SMALL_BUFFER as ::core::ffi::c_int as int8_t;
    }
    index = lxb_encoding_encode_gb18030_range(cp);
    let fresh196 = php_zend_helpers::ptr_read(data);
    php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
    php_zend_helpers::ptr_write(fresh196, index
        .wrapping_div(
            (10 as ::core::ffi::c_int * 126 as ::core::ffi::c_int
                * 10 as ::core::ffi::c_int) as uint32_t,
        )
        .wrapping_add(0x81 as uint32_t) as lxb_char_t);
    let fresh197 = php_zend_helpers::ptr_read(data);
    php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
    php_zend_helpers::ptr_write(fresh197, index
        .wrapping_rem(
            (10 as ::core::ffi::c_int * 126 as ::core::ffi::c_int
                * 10 as ::core::ffi::c_int) as uint32_t,
        )
        .wrapping_div((10 as ::core::ffi::c_int * 126 as ::core::ffi::c_int) as uint32_t)
        .wrapping_add(0x30 as uint32_t) as lxb_char_t);
    index = index
        .wrapping_rem(
            (10 as ::core::ffi::c_int * 126 as ::core::ffi::c_int
                * 10 as ::core::ffi::c_int) as uint32_t,
        )
        .wrapping_rem(
            (10 as ::core::ffi::c_int * 126 as ::core::ffi::c_int) as uint32_t,
        );
    let fresh198 = php_zend_helpers::ptr_read(data);
    php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
    php_zend_helpers::ptr_write(fresh198, index.wrapping_div(10 as uint32_t).wrapping_add(0x81 as uint32_t)
        as lxb_char_t);
    let fresh199 = php_zend_helpers::ptr_read(data);
    php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
    php_zend_helpers::ptr_write(fresh199, index.wrapping_rem(10 as uint32_t).wrapping_add(0x30 as uint32_t)
        as lxb_char_t);
    return 4 as int8_t;
    }
#[no_mangle]
pub fn lxb_encoding_encode_macintosh_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh200 = *data;
        *data = (*data).offset(1);
        *fresh200 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_macintosh as *const lexbor_shs_hash_t,
        343 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh201 = *data;
    *data = (*data).offset(1);
    *fresh201 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_replacement_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
    return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
#[no_mangle]
pub fn lxb_encoding_encode_windows_1250_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh202 = *data;
        *data = (*data).offset(1);
        *fresh202 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_windows_1250 as *const lexbor_shs_hash_t,
        432 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh203 = *data;
    *data = (*data).offset(1);
    *fresh203 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_windows_1251_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh204 = *data;
        *data = (*data).offset(1);
        *fresh204 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_windows_1251 as *const lexbor_shs_hash_t,
        362 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh205 = *data;
    *data = (*data).offset(1);
    *fresh205 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_windows_1252_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh206 = *data;
        *data = (*data).offset(1);
        *fresh206 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_windows_1252 as *const lexbor_shs_hash_t,
        373 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh207 = *data;
    *data = (*data).offset(1);
    *fresh207 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_windows_1253_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh208 = *data;
        *data = (*data).offset(1);
        *fresh208 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_windows_1253 as *const lexbor_shs_hash_t,
        354 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh209 = *data;
    *data = (*data).offset(1);
    *fresh209 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_windows_1254_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh210 = *data;
        *data = (*data).offset(1);
        *fresh210 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_windows_1254 as *const lexbor_shs_hash_t,
        354 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh211 = *data;
    *data = (*data).offset(1);
    *fresh211 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_windows_1255_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh212 = *data;
        *data = (*data).offset(1);
        *fresh212 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_windows_1255 as *const lexbor_shs_hash_t,
        467 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh213 = *data;
    *data = (*data).offset(1);
    *fresh213 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_windows_1256_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh214 = *data;
        *data = (*data).offset(1);
        *fresh214 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_windows_1256 as *const lexbor_shs_hash_t,
        343 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh215 = *data;
    *data = (*data).offset(1);
    *fresh215 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_windows_1257_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh216 = *data;
        *data = (*data).offset(1);
        *fresh216 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_windows_1257 as *const lexbor_shs_hash_t,
        355 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh217 = *data;
    *data = (*data).offset(1);
    *fresh217 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_windows_1258_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh218 = *data;
        *data = (*data).offset(1);
        *fresh218 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_windows_1258 as *const lexbor_shs_hash_t,
        405 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh219 = *data;
    *data = (*data).offset(1);
    *fresh219 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_windows_874_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh220 = *data;
        *data = (*data).offset(1);
        *fresh220 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_windows_874 as *const lexbor_shs_hash_t,
        359 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh221 = *data;
    *data = (*data).offset(1);
    *fresh221 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_x_mac_cyrillic_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    unsafe {
    let mut hash: *const lexbor_shs_hash_t = ::core::ptr::null::<lexbor_shs_hash_t>();
    if cp < 0x80 as lxb_codepoint_t {
        let fresh222 = *data;
        *data = (*data).offset(1);
        *fresh222 = cp as lxb_char_t;
        return 1 as int8_t;
    }
    hash = lexbor_shs_hash_get_static(
        &raw const lxb_encoding_single_hash_x_mac_cyrillic as *const lexbor_shs_hash_t,
        373 as size_t,
        cp as uint32_t,
    );
    if php_zend_type_core::ptr_is_absent(hash.is_null()) {
        return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
    let fresh223 = *data;
    *data = (*data).offset(1);
    *fresh223 = (*hash).value as uintptr_t as lxb_char_t;
    return 1 as int8_t;
    }
}
#[no_mangle]
pub fn lxb_encoding_encode_x_user_defined_single(
    mut ctx: *mut lxb_encoding_encode_t,
    mut data: *mut *mut lxb_char_t,
    mut end: *const lxb_char_t,
    mut cp: lxb_codepoint_t,
) -> int8_t {
    if cp < 0x80 as lxb_codepoint_t {
        let fresh224 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh224, cp as lxb_char_t);
        return 1 as int8_t;
    }
    if cp >= 0xf780 as lxb_codepoint_t && cp <= 0xf7ff as lxb_codepoint_t {
        let fresh225 = php_zend_helpers::ptr_read(data);
        php_zend_helpers::ptr_write(data, php_zend_helpers::ptr_mut(data).wrapping_offset(1));
        php_zend_helpers::ptr_write(fresh225, cp
            .wrapping_sub(0xf780 as lxb_codepoint_t)
            .wrapping_add(0x80 as lxb_codepoint_t) as lxb_char_t);
        return 1 as int8_t;
    }
    return LXB_ENCODING_ENCODE_ERROR as ::core::ffi::c_int as int8_t;
    }
