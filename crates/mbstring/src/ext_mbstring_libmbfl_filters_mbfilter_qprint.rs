
use php_zend_helpers::OffsetFromExt as _;
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type zend_ulong = uint64_t;
pub type ZEND_RESULT_CODE = ::core::ffi::c_int;
pub const FAILURE: ZEND_RESULT_CODE = -1;
pub const SUCCESS: ZEND_RESULT_CODE = 0;
pub type zend_result = ZEND_RESULT_CODE;
pub type zend_string = _zend_string;
pub type _zend_string = php_zend_layout::ZendString;
pub type zend_refcounted_h = _zend_refcounted_h;
pub type _zend_refcounted_h = php_zend_layout::ZendRefcountedH;
pub type C2RustUnnamed = php_zend_layout::GcHeaderU;
pub type mbfl_no_encoding = ::core::ffi::c_int;
pub const mbfl_no_encoding_charset_max: mbfl_no_encoding = 82;
pub const mbfl_no_encoding_cp50222: mbfl_no_encoding = 81;
pub const mbfl_no_encoding_cp50221: mbfl_no_encoding = 80;
pub const mbfl_no_encoding_cp50220: mbfl_no_encoding = 79;
pub const mbfl_no_encoding_cp850: mbfl_no_encoding = 78;
pub const mbfl_no_encoding_armscii8: mbfl_no_encoding = 77;
pub const mbfl_no_encoding_8859_16: mbfl_no_encoding = 76;
pub const mbfl_no_encoding_koi8u: mbfl_no_encoding = 75;
pub const mbfl_no_encoding_koi8r: mbfl_no_encoding = 74;
pub const mbfl_no_encoding_cp866: mbfl_no_encoding = 73;
pub const mbfl_no_encoding_cp1251: mbfl_no_encoding = 72;
pub const mbfl_no_encoding_hz: mbfl_no_encoding = 71;
pub const mbfl_no_encoding_uhc: mbfl_no_encoding = 70;
pub const mbfl_no_encoding_2022kr: mbfl_no_encoding = 69;
pub const mbfl_no_encoding_euc_kr: mbfl_no_encoding = 68;
pub const mbfl_no_encoding_cp950: mbfl_no_encoding = 67;
pub const mbfl_no_encoding_big5: mbfl_no_encoding = 66;
pub const mbfl_no_encoding_euc_tw: mbfl_no_encoding = 65;
pub const mbfl_no_encoding_cp936: mbfl_no_encoding = 64;
pub const mbfl_no_encoding_euc_cn: mbfl_no_encoding = 63;
pub const mbfl_no_encoding_8859_15: mbfl_no_encoding = 62;
pub const mbfl_no_encoding_8859_14: mbfl_no_encoding = 61;
pub const mbfl_no_encoding_8859_13: mbfl_no_encoding = 60;
pub const mbfl_no_encoding_8859_10: mbfl_no_encoding = 59;
pub const mbfl_no_encoding_8859_9: mbfl_no_encoding = 58;
pub const mbfl_no_encoding_8859_8: mbfl_no_encoding = 57;
pub const mbfl_no_encoding_8859_7: mbfl_no_encoding = 56;
pub const mbfl_no_encoding_8859_6: mbfl_no_encoding = 55;
pub const mbfl_no_encoding_8859_5: mbfl_no_encoding = 54;
pub const mbfl_no_encoding_8859_4: mbfl_no_encoding = 53;
pub const mbfl_no_encoding_8859_3: mbfl_no_encoding = 52;
pub const mbfl_no_encoding_8859_2: mbfl_no_encoding = 51;
pub const mbfl_no_encoding_8859_1: mbfl_no_encoding = 50;
pub const mbfl_no_encoding_cp1254: mbfl_no_encoding = 49;
pub const mbfl_no_encoding_cp1252: mbfl_no_encoding = 48;
pub const mbfl_no_encoding_gb18030_2022: mbfl_no_encoding = 47;
pub const mbfl_no_encoding_gb18030: mbfl_no_encoding = 46;
pub const mbfl_no_encoding_2022jpms: mbfl_no_encoding = 45;
pub const mbfl_no_encoding_2022jp_kddi: mbfl_no_encoding = 44;
pub const mbfl_no_encoding_2022jp_2004: mbfl_no_encoding = 43;
pub const mbfl_no_encoding_2022jp: mbfl_no_encoding = 42;
pub const mbfl_no_encoding_jis: mbfl_no_encoding = 41;
pub const mbfl_no_encoding_cp51932: mbfl_no_encoding = 40;
pub const mbfl_no_encoding_sjiswin: mbfl_no_encoding = 39;
pub const mbfl_no_encoding_cp932: mbfl_no_encoding = 38;
pub const mbfl_no_encoding_sjis2004: mbfl_no_encoding = 37;
pub const mbfl_no_encoding_sjis_mac: mbfl_no_encoding = 36;
pub const mbfl_no_encoding_sjis_sb: mbfl_no_encoding = 35;
pub const mbfl_no_encoding_sjis_kddi: mbfl_no_encoding = 34;
pub const mbfl_no_encoding_sjis_docomo: mbfl_no_encoding = 33;
pub const mbfl_no_encoding_eucjp_win: mbfl_no_encoding = 32;
pub const mbfl_no_encoding_sjis: mbfl_no_encoding = 31;
pub const mbfl_no_encoding_eucjp2004: mbfl_no_encoding = 30;
pub const mbfl_no_encoding_euc_jp: mbfl_no_encoding = 29;
pub const mbfl_no_encoding_ascii: mbfl_no_encoding = 28;
pub const mbfl_no_encoding_utf7imap: mbfl_no_encoding = 27;
pub const mbfl_no_encoding_utf7: mbfl_no_encoding = 26;
pub const mbfl_no_encoding_utf8_sb: mbfl_no_encoding = 25;
pub const mbfl_no_encoding_utf8_kddi_b: mbfl_no_encoding = 24;
pub const mbfl_no_encoding_utf8_kddi_a: mbfl_no_encoding = 23;
pub const mbfl_no_encoding_utf8_docomo: mbfl_no_encoding = 22;
pub const mbfl_no_encoding_utf8: mbfl_no_encoding = 21;
pub const mbfl_no_encoding_utf16le: mbfl_no_encoding = 20;
pub const mbfl_no_encoding_utf16be: mbfl_no_encoding = 19;
pub const mbfl_no_encoding_utf16: mbfl_no_encoding = 18;
pub const mbfl_no_encoding_utf32le: mbfl_no_encoding = 17;
pub const mbfl_no_encoding_utf32be: mbfl_no_encoding = 16;
pub const mbfl_no_encoding_utf32: mbfl_no_encoding = 15;
pub const mbfl_no_encoding_ucs2le: mbfl_no_encoding = 14;
pub const mbfl_no_encoding_ucs2be: mbfl_no_encoding = 13;
pub const mbfl_no_encoding_ucs2: mbfl_no_encoding = 12;
pub const mbfl_no_encoding_ucs4le: mbfl_no_encoding = 11;
pub const mbfl_no_encoding_ucs4be: mbfl_no_encoding = 10;
pub const mbfl_no_encoding_ucs4: mbfl_no_encoding = 9;
pub const mbfl_no_encoding_charset_min: mbfl_no_encoding = 8;
pub const mbfl_no_encoding_8bit: mbfl_no_encoding = 7;
pub const mbfl_no_encoding_7bit: mbfl_no_encoding = 6;
pub const mbfl_no_encoding_qprint: mbfl_no_encoding = 5;
pub const mbfl_no_encoding_html_ent: mbfl_no_encoding = 4;
pub const mbfl_no_encoding_uuencode: mbfl_no_encoding = 3;
pub const mbfl_no_encoding_base64: mbfl_no_encoding = 2;
pub const mbfl_no_encoding_wchar: mbfl_no_encoding = 1;
pub const mbfl_no_encoding_pass: mbfl_no_encoding = 0;
pub const mbfl_no_encoding_invalid: mbfl_no_encoding = -1;
pub type _mbfl_convert_filter = php_zend_layout::NominalMbflConvertFilter<mbfl_no_encoding, mb_to_wchar_fn, mb_from_wchar_fn, mb_check_fn, mb_cut_fn>;
pub type mbfl_encoding = php_zend_layout::MbflEncoding<mbfl_no_encoding, mbfl_convert_vtbl, mb_to_wchar_fn, mb_from_wchar_fn, mb_check_fn, mb_cut_fn>;
pub type mb_cut_fn = php_zend_layout::MbCutFn<zend_string>;
pub type mb_check_fn = php_zend_layout::MbCheckFn;
pub type mb_from_wchar_fn = php_zend_layout::MbFromWcharFn<mb_convert_buf>;
pub type mb_convert_buf = php_zend_layout::MbConvertBuf<zend_string>;
pub type mb_to_wchar_fn = php_zend_layout::MbToWcharFn;
pub type mbfl_convert_vtbl = php_zend_layout::MbflConvertVtbl<mbfl_no_encoding, _mbfl_convert_filter>;
pub type flush_function_t = php_zend_layout::FlushFunctionT;
pub type output_function_t = php_zend_layout::OutputFunctionT;
pub type filter_flush_t = php_zend_layout::FilterFlushT<mbfl_convert_filter>;
pub type mbfl_convert_filter = _mbfl_convert_filter;
use php_zend_helpers::mb_convert_buf_ensure;
use crate::ext_mbstring_libmbfl_mbfl_mbfl_convert::mbfl_filt_conv_common_ctor;

use php_zend_helpers::mb_convert_buf_add;

use php_zend_helpers::mb_convert_buf_add2;

use php_zend_helpers::mb_convert_buf_add3;

static mbfl_encoding_qprint_aliases: php_zend_helpers::SyncStatic<[*const ::core::ffi::c_char; 2]> = php_zend_helpers::SyncStatic([
    b"qprint\0" as *const u8 as *const ::core::ffi::c_char,
    ::core::ptr::null::<::core::ffi::c_char>(),
]);
#[no_mangle]
pub static mbfl_encoding_qprint: php_zend_helpers::SyncStatic<mbfl_encoding> = php_zend_helpers::SyncStatic({
    mbfl_encoding {
        no_encoding: mbfl_no_encoding_qprint,
        name: b"Quoted-Printable\0" as *const u8 as *const ::core::ffi::c_char,
        mime_name: b"Quoted-Printable\0" as *const u8 as *const ::core::ffi::c_char,
        aliases: &raw const mbfl_encoding_qprint_aliases as *mut *const ::core::ffi::c_char,
        mblen_table: ::core::ptr::null::<::core::ffi::c_uchar>(),
        flag: MBFL_ENCTYPE_GL_UNSAFE as ::core::ffi::c_uint,
        input_filter: ::core::ptr::null::<mbfl_convert_vtbl>(),
        output_filter: ::core::ptr::null::<mbfl_convert_vtbl>(),
        to_wchar: Some(
            mb_qprint_to_wchar
               ,
        ),
        from_wchar: Some(
            mb_wchar_to_qprint
               ,
        ),
        check: None,
        cut: None,
    }
});
pub static vtbl_8bit_qprint: mbfl_convert_vtbl = {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_8bit,
        to: mbfl_no_encoding_qprint,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor,
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_qprintenc
               ,
        ),
        filter_flush: Some(
            mbfl_filt_conv_qprintenc_flush
               ,
        ),
        filter_copy: None,
    }
};
pub static vtbl_qprint_8bit: mbfl_convert_vtbl = {
    mbfl_convert_vtbl {
        from: mbfl_no_encoding_qprint,
        to: mbfl_no_encoding_8bit,
        filter_ctor: Some(
            mbfl_filt_conv_common_ctor,
        ),
        filter_dtor: None,
        filter_function: Some(
            mbfl_filt_conv_qprintdec
               ,
        ),
        filter_flush: Some(
            mbfl_filt_conv_qprintdec_flush
               ,
        ),
        filter_copy: None,
    }
};
pub fn mbfl_filt_conv_qprintenc(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut s: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    match php_zend_helpers::ptr_mut(filter).status & 0xff as ::core::ffi::c_int {
        0 => {
            php_zend_helpers::ptr_mut(filter).cache = c;
            php_zend_helpers::ptr_mut(filter).status += 1;
        }
        _ => {
            s = php_zend_helpers::ptr_mut(filter).cache;
            php_zend_helpers::ptr_mut(filter).cache = c;
            n = (php_zend_helpers::ptr_mut(filter).status & 0xff00 as ::core::ffi::c_int) >> 8 as ::core::ffi::c_int;
            if s == 0 as ::core::ffi::c_int {
                if Some(
                    (php_zend_helpers::ptr_read(filter))
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(s, php_zend_helpers::ptr_mut(filter).data)
                    < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                php_zend_helpers::ptr_mut(filter).status &= !(0xff00 as ::core::ffi::c_int);
            } else if s == '\n' as i32 || s == '\r' as i32 && c != '\n' as i32 {
                if Some(
                    (php_zend_helpers::ptr_read(filter))
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")('\r' as i32, php_zend_helpers::ptr_mut(filter).data)
                    < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                if Some(
                    (php_zend_helpers::ptr_read(filter))
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")('\n' as i32, php_zend_helpers::ptr_mut(filter).data)
                    < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                php_zend_helpers::ptr_mut(filter).status &= !(0xff00 as ::core::ffi::c_int);
            } else if !(s == 0xd as ::core::ffi::c_int) {
                if n >= 72 as ::core::ffi::c_int {
                    if Some(
                        (php_zend_helpers::ptr_read(filter))
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(
                        '=' as i32, php_zend_helpers::ptr_mut(filter).data
                    ) < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                    if Some(
                        (php_zend_helpers::ptr_read(filter))
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(
                        '\r' as i32, (php_zend_helpers::ptr_mut(filter)).data
                    ) < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                    if Some(
                        (php_zend_helpers::ptr_read(filter))
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(
                        '\n' as i32, (php_zend_helpers::ptr_mut(filter)).data
                    ) < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                    (php_zend_helpers::ptr_mut(filter)).status &= !(0xff00 as ::core::ffi::c_int);
                }
                if s <= 0 as ::core::ffi::c_int
                    || s >= 0x80 as ::core::ffi::c_int
                    || s == '=' as i32
                {
                    if Some(
                        (php_zend_helpers::ptr_read(filter))
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(
                        '=' as i32, (php_zend_helpers::ptr_mut(filter)).data
                    ) < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                    n = s >> 4 as ::core::ffi::c_int & 0xf as ::core::ffi::c_int;
                    if n < 10 as ::core::ffi::c_int {
                        n += 48 as ::core::ffi::c_int;
                    } else {
                        n += 55 as ::core::ffi::c_int;
                    }
                    if Some(
                        (php_zend_helpers::ptr_read(filter))
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(n, (php_zend_helpers::ptr_mut(filter)).data)
                        < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                    n = s & 0xf as ::core::ffi::c_int;
                    if n < 10 as ::core::ffi::c_int {
                        n += 48 as ::core::ffi::c_int;
                    } else {
                        n += 55 as ::core::ffi::c_int;
                    }
                    if Some(
                        (php_zend_helpers::ptr_read(filter))
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(n, (php_zend_helpers::ptr_mut(filter)).data)
                        < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                    (php_zend_helpers::ptr_mut(filter)).status += 0x300 as ::core::ffi::c_int;
                } else {
                    if Some(
                        (php_zend_helpers::ptr_read(filter))
                            .output_function
                            .expect("non-null function pointer"),
                    )
                    .expect("non-null function pointer")(s, (php_zend_helpers::ptr_mut(filter)).data)
                        < 0 as ::core::ffi::c_int
                    {
                        return -(1 as ::core::ffi::c_int);
                    }
                    (php_zend_helpers::ptr_mut(filter)).status += 0x100 as ::core::ffi::c_int;
                }
            }
        }
    }
    return 0 as ::core::ffi::c_int;
    }
pub fn mbfl_filt_conv_qprintenc_flush(
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    if Some(
        (php_zend_helpers::ptr_read(filter))
            .filter_function
            .expect("non-null function pointer"),
    )
    .expect("non-null function pointer")('\0' as i32, filter)
        < 0 as ::core::ffi::c_int
    {
        return -(1 as ::core::ffi::c_int);
    }
    php_zend_helpers::ptr_mut(filter).status &= !(0xffff as ::core::ffi::c_int);
    php_zend_helpers::ptr_mut(filter).cache = 0 as ::core::ffi::c_int;
    if php_zend_helpers::ptr_mut(filter).flush_function.is_some() {
        Some(php_zend_helpers::ptr_mut(filter).flush_function.expect("non-null function pointer"))
            .expect("non-null function pointer")(php_zend_helpers::ptr_mut(filter).data);
    }
    return 0 as ::core::ffi::c_int;
    }
static hex2code_map: [::core::ffi::c_int; 256] = [
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    0 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    3 as ::core::ffi::c_int,
    4 as ::core::ffi::c_int,
    5 as ::core::ffi::c_int,
    6 as ::core::ffi::c_int,
    7 as ::core::ffi::c_int,
    8 as ::core::ffi::c_int,
    9 as ::core::ffi::c_int,
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    10 as ::core::ffi::c_int,
    11 as ::core::ffi::c_int,
    12 as ::core::ffi::c_int,
    13 as ::core::ffi::c_int,
    14 as ::core::ffi::c_int,
    15 as ::core::ffi::c_int,
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    10 as ::core::ffi::c_int,
    11 as ::core::ffi::c_int,
    12 as ::core::ffi::c_int,
    13 as ::core::ffi::c_int,
    14 as ::core::ffi::c_int,
    15 as ::core::ffi::c_int,
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
    -(1 as ::core::ffi::c_int),
];
pub fn mbfl_filt_conv_qprintdec(
    mut c: ::core::ffi::c_int,
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut n: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    match php_zend_helpers::ptr_mut(filter).status {
        1 => {
            if hex2code_map[(c & 0xff as ::core::ffi::c_int) as usize] >= 0 as ::core::ffi::c_int {
                php_zend_helpers::ptr_mut(filter).cache = c;
                php_zend_helpers::ptr_mut(filter).status = 2 as ::core::ffi::c_int;
            } else if c == 0xd as ::core::ffi::c_int {
                php_zend_helpers::ptr_mut(filter).status = 3 as ::core::ffi::c_int;
            } else if c == 0xa as ::core::ffi::c_int {
                php_zend_helpers::ptr_mut(filter).status = 0 as ::core::ffi::c_int;
            } else {
                if Some(
                    (php_zend_helpers::ptr_read(filter))
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    0x3d as ::core::ffi::c_int, php_zend_helpers::ptr_mut(filter).data
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                if Some(
                    (php_zend_helpers::ptr_read(filter))
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(c, php_zend_helpers::ptr_mut(filter).data)
                    < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                php_zend_helpers::ptr_mut(filter).status = 0 as ::core::ffi::c_int;
            }
        }
        2 => {
            m = hex2code_map[(c & 0xff as ::core::ffi::c_int) as usize];
            if m < 0 as ::core::ffi::c_int {
                if Some(
                    (php_zend_helpers::ptr_read(filter))
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    0x3d as ::core::ffi::c_int, php_zend_helpers::ptr_mut(filter).data
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                if Some(
                    (php_zend_helpers::ptr_read(filter))
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(
                    php_zend_helpers::ptr_mut(filter).cache, php_zend_helpers::ptr_mut(filter).data
                ) < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
                n = c;
            } else {
                n = hex2code_map[php_zend_helpers::ptr_mut(filter).cache as usize] << 4 as ::core::ffi::c_int | m;
            }
            if Some(
                (php_zend_helpers::ptr_read(filter))
                    .output_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(n, (php_zend_helpers::ptr_mut(filter)).data)
                < 0 as ::core::ffi::c_int
            {
                return -(1 as ::core::ffi::c_int);
            }
            (php_zend_helpers::ptr_mut(filter)).status = 0 as ::core::ffi::c_int;
        }
        3 => {
            if c != 0xa as ::core::ffi::c_int {
                if Some(
                    (php_zend_helpers::ptr_read(filter))
                        .output_function
                        .expect("non-null function pointer"),
                )
                .expect("non-null function pointer")(c, (php_zend_helpers::ptr_mut(filter)).data)
                    < 0 as ::core::ffi::c_int
                {
                    return -(1 as ::core::ffi::c_int);
                }
            }
            (php_zend_helpers::ptr_mut(filter)).status = 0 as ::core::ffi::c_int;
        }
        _ => {
            if c == 0x3d as ::core::ffi::c_int {
                (php_zend_helpers::ptr_mut(filter)).status = 1 as ::core::ffi::c_int;
            } else if Some(
                (php_zend_helpers::ptr_read(filter))
                    .output_function
                    .expect("non-null function pointer"),
            )
            .expect("non-null function pointer")(c, (php_zend_helpers::ptr_mut(filter)).data)
                < 0 as ::core::ffi::c_int
            {
                return -(1 as ::core::ffi::c_int);
            }
        }
    }
    return 0 as ::core::ffi::c_int;
    }
pub fn mbfl_filt_conv_qprintdec_flush(
    mut filter: *mut mbfl_convert_filter,
) -> ::core::ffi::c_int {
    let mut status: ::core::ffi::c_int = 0;
    let mut cache: ::core::ffi::c_int = 0;
    status = php_zend_helpers::ptr_mut(filter).status;
    cache = php_zend_helpers::ptr_mut(filter).cache;
    php_zend_helpers::ptr_mut(filter).status = 0 as ::core::ffi::c_int;
    php_zend_helpers::ptr_mut(filter).cache = 0 as ::core::ffi::c_int;
    if status == 1 as ::core::ffi::c_int {
        if Some(
            (php_zend_helpers::ptr_read(filter))
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(0x3d as ::core::ffi::c_int, php_zend_helpers::ptr_mut(filter).data)
            < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
    } else if status == 2 as ::core::ffi::c_int {
        if Some(
            (php_zend_helpers::ptr_read(filter))
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(0x3d as ::core::ffi::c_int, php_zend_helpers::ptr_mut(filter).data)
            < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
        if Some(
            (php_zend_helpers::ptr_read(filter))
                .output_function
                .expect("non-null function pointer"),
        )
        .expect("non-null function pointer")(cache, php_zend_helpers::ptr_mut(filter).data)
            < 0 as ::core::ffi::c_int
        {
            return -(1 as ::core::ffi::c_int);
        }
    }
    if php_zend_helpers::ptr_mut(filter).flush_function.is_some() {
        Some(php_zend_helpers::ptr_mut(filter).flush_function.expect("non-null function pointer"))
            .expect("non-null function pointer")(php_zend_helpers::ptr_mut(filter).data);
    }
    return 0 as ::core::ffi::c_int;
    }
fn mb_qprint_to_wchar(
    mut in_0: *mut *mut ::core::ffi::c_uchar,
    mut in_len: *mut size_t,
    mut buf: *mut uint32_t,
    mut bufsize: size_t,
    mut state: *mut ::core::ffi::c_uint,
) -> size_t {
    unsafe {
    let mut p: *mut ::core::ffi::c_uchar = *in_0;
    let mut e: *mut ::core::ffi::c_uchar = p.offset(*in_len as isize);
    let mut out: *mut uint32_t = buf;
    let mut limit: *mut uint32_t = buf
        .offset(bufsize as isize)
        .offset(-(2 as ::core::ffi::c_int as isize));
    while p < e && out < limit {
        let fresh8 = p;
        p = p.offset(1);
        let mut c: ::core::ffi::c_uchar = *fresh8;
        if c as ::core::ffi::c_int == '=' as i32 && p < e {
            let fresh9 = p;
            p = p.offset(1);
            let mut c2: ::core::ffi::c_uchar = *fresh9;
            if hex2code_map[c2 as usize] >= 0 as ::core::ffi::c_int && p < e {
                let fresh10 = p;
                p = p.offset(1);
                let mut c3: ::core::ffi::c_uchar = *fresh10;
                if hex2code_map[c3 as usize] >= 0 as ::core::ffi::c_int {
                    let fresh11 = out;
                    out = out.offset(1);
                    *fresh11 = (hex2code_map[c2 as usize] << 4 as ::core::ffi::c_int
                        | hex2code_map[c3 as usize]) as uint32_t;
                } else {
                    let fresh12 = out;
                    out = out.offset(1);
                    *fresh12 = '=' as i32 as uint32_t;
                    let fresh13 = out;
                    out = out.offset(1);
                    *fresh13 = c2 as uint32_t;
                    let fresh14 = out;
                    out = out.offset(1);
                    *fresh14 = c3 as uint32_t;
                }
            } else if c2 as ::core::ffi::c_int == '\r' as i32 && p < e {
                let fresh15 = p;
                p = p.offset(1);
                let mut c3_0: ::core::ffi::c_uchar = *fresh15;
                if c3_0 as ::core::ffi::c_int != '\n' as i32 {
                    let fresh16 = out;
                    out = out.offset(1);
                    *fresh16 = c3_0 as uint32_t;
                }
            } else if c2 as ::core::ffi::c_int != '\n' as i32 {
                let fresh17 = out;
                out = out.offset(1);
                *fresh17 = '=' as i32 as uint32_t;
                let fresh18 = out;
                out = out.offset(1);
                *fresh18 = c2 as uint32_t;
            }
        } else {
            let fresh19 = out;
            out = out.offset(1);
            *fresh19 = c as uint32_t;
        }
    }
    *in_len = e.c_offset_from(p) as ::core::ffi::c_long as size_t;
    *in_0 = p;
    return out.c_offset_from(buf) as ::core::ffi::c_long as size_t;
    }
}
fn qprint_enc_nibble(mut nibble: ::core::ffi::c_uchar) -> ::core::ffi::c_uchar {
    if (nibble as ::core::ffi::c_int) < 10 as ::core::ffi::c_int {
        return (nibble as ::core::ffi::c_int + '0' as i32) as ::core::ffi::c_uchar;
    } else {
        return (nibble as ::core::ffi::c_int - 10 as ::core::ffi::c_int + 'A' as i32)
            as ::core::ffi::c_uchar;
    };
}
fn mb_wchar_to_qprint(
    mut in_0: *mut uint32_t,
    mut len: size_t,
    mut buf: *mut mb_convert_buf,
    mut end: bool,
) {
    unsafe {
    let mut out: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut limit: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    out = (*buf).out;
    limit = (*buf).limit;
    if (mb_convert_buf_ensure(buf, &raw mut out, &raw mut limit, len) as ::core::ffi::c_int
        == SUCCESS as ::core::ffi::c_int) == false
    {
        return;
    }
    let mut chars_output: ::core::ffi::c_uint = (*buf).state as ::core::ffi::c_uint;
    loop {
        let fresh6 = len;
        len = len.wrapping_sub(1);
        if !(php_zend_type_core::value_is_nonzero(fresh6)) {
            break;
        }
        let fresh7 = in_0;
        in_0 = in_0.offset(1);
        let mut w: uint32_t = *fresh7;
        if php_zend_type_core::value_is_zero(w) {
            out = mb_convert_buf_add(out, '\0' as i32 as ::core::ffi::c_char);
            chars_output = 0 as ::core::ffi::c_uint;
        } else if w == '\n' as i32 as uint32_t {
            if (mb_convert_buf_ensure(
                buf,
                &raw mut out,
                &raw mut limit,
                len.wrapping_add(2 as size_t),
            ) as ::core::ffi::c_int
                == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                as ::core::ffi::c_long
                == 0
            {
                return;
            }
            out = mb_convert_buf_add2(
                out,
                '\r' as i32 as ::core::ffi::c_char,
                '\n' as i32 as ::core::ffi::c_char,
            );
            chars_output = 0 as ::core::ffi::c_uint;
        } else {
            if w == '\r' as i32 as uint32_t {
                continue;
            }
            if chars_output >= 72 as ::core::ffi::c_uint {
                if (mb_convert_buf_ensure(
                    buf,
                    &raw mut out,
                    &raw mut limit,
                    len.wrapping_add(4 as size_t),
                ) as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    == 0
                {
                    return;
                }
                out = mb_convert_buf_add3(
                    out,
                    '=' as i32 as ::core::ffi::c_char,
                    '\r' as i32 as ::core::ffi::c_char,
                    '\n' as i32 as ::core::ffi::c_char,
                );
                chars_output = 0 as ::core::ffi::c_uint;
            }
            if w >= 0x80 as uint32_t || w == '=' as i32 as uint32_t {
                if (mb_convert_buf_ensure(
                    buf,
                    &raw mut out,
                    &raw mut limit,
                    len.wrapping_add(3 as size_t),
                ) as ::core::ffi::c_int
                    == SUCCESS as ::core::ffi::c_int) as ::core::ffi::c_int
                    as ::core::ffi::c_long
                    == 0
                {
                    return;
                }
                out = mb_convert_buf_add3(
                    out,
                    '=' as i32 as ::core::ffi::c_char,
                    qprint_enc_nibble(
                        (w >> 4 as ::core::ffi::c_int & 0xf as uint32_t) as ::core::ffi::c_uchar,
                    ) as ::core::ffi::c_char,
                    qprint_enc_nibble((w & 0xf as uint32_t) as ::core::ffi::c_uchar)
                        as ::core::ffi::c_char,
                );
                chars_output = chars_output.wrapping_add(3 as ::core::ffi::c_uint);
            } else {
                out = mb_convert_buf_add(out, w as ::core::ffi::c_char);
                chars_output = chars_output.wrapping_add(1);
            }
        }
    }
    (*buf).state = chars_output as uint32_t;
    (*buf).out = out;
    (*buf).limit = limit;
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const MBFL_ENCTYPE_GL_UNSAFE: ::core::ffi::c_int = 0x4000 as ::core::ffi::c_int;
