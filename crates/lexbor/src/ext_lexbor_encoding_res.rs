extern "C" {
    fn lxb_encoding_encode_default(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_auto(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_undefined(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_big5(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_euc_jp(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_euc_kr(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_gbk(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_ibm866(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_iso_2022_jp(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_iso_8859_10(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_iso_8859_13(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_iso_8859_14(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_iso_8859_15(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_iso_8859_16(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_iso_8859_2(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_iso_8859_3(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_iso_8859_4(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_iso_8859_5(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_iso_8859_6(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_iso_8859_7(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_iso_8859_8(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_iso_8859_8_i(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_koi8_r(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_koi8_u(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_shift_jis(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_utf_16be(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_utf_16le(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_utf_8(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_gb18030(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_macintosh(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_replacement(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_windows_1250(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_windows_1251(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_windows_1252(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_windows_1253(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_windows_1254(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_windows_1255(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_windows_1256(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_windows_1257(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_windows_1258(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_windows_874(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_x_mac_cyrillic(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_x_user_defined(
        ctx: *mut lxb_encoding_encode_t,
        cp: *mut *const lxb_codepoint_t,
        end: *const lxb_codepoint_t,
    ) -> lxb_status_t;
    fn lxb_encoding_encode_default_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_auto_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_undefined_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_big5_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_euc_jp_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_euc_kr_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_gbk_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_ibm866_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_iso_2022_jp_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_iso_8859_10_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_iso_8859_13_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_iso_8859_14_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_iso_8859_15_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_iso_8859_16_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_iso_8859_2_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_iso_8859_3_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_iso_8859_4_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_iso_8859_5_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_iso_8859_6_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_iso_8859_7_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_iso_8859_8_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_iso_8859_8_i_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_koi8_r_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_koi8_u_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_shift_jis_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_utf_16be_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_utf_16le_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_utf_8_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_gb18030_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_macintosh_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_replacement_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_windows_1250_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_windows_1251_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_windows_1252_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_windows_1253_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_windows_1254_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_windows_1255_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_windows_1256_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_windows_1257_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_windows_1258_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_windows_874_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_x_mac_cyrillic_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_encode_x_user_defined_single(
        ctx: *mut lxb_encoding_encode_t,
        data: *mut *mut lxb_char_t,
        end: *const lxb_char_t,
        cp: lxb_codepoint_t,
    ) -> int8_t;
    fn lxb_encoding_decode_default(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_auto(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_undefined(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_big5(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_euc_jp(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_euc_kr(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_gbk(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_ibm866(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_iso_2022_jp(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_iso_8859_10(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_iso_8859_13(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_iso_8859_14(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_iso_8859_15(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_iso_8859_16(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_iso_8859_2(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_iso_8859_3(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_iso_8859_4(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_iso_8859_5(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_iso_8859_6(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_iso_8859_7(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_iso_8859_8(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_iso_8859_8_i(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_koi8_r(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_koi8_u(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_shift_jis(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_utf_16be(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_utf_16le(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_utf_8(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_gb18030(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_macintosh(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_replacement(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_windows_1250(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_windows_1251(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_windows_1252(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_windows_1253(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_windows_1254(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_windows_1255(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_windows_1256(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_windows_1257(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_windows_1258(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_windows_874(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_x_mac_cyrillic(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_x_user_defined(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_status_t;
    fn lxb_encoding_decode_default_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_auto_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_undefined_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_big5_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_euc_jp_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_euc_kr_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_gbk_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_ibm866_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_iso_2022_jp_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_iso_8859_10_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_iso_8859_13_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_iso_8859_14_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_iso_8859_15_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_iso_8859_16_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_iso_8859_2_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_iso_8859_3_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_iso_8859_4_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_iso_8859_5_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_iso_8859_6_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_iso_8859_7_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_iso_8859_8_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_iso_8859_8_i_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_koi8_r_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_koi8_u_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_shift_jis_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_utf_16be_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_utf_16le_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_utf_8_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_gb18030_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_macintosh_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_replacement_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_windows_1250_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_windows_1251_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_windows_1252_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_windows_1253_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_windows_1254_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_windows_1255_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_windows_1256_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_windows_1257_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_windows_1258_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_windows_874_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_x_mac_cyrillic_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
    fn lxb_encoding_decode_x_user_defined_single(
        ctx: *mut lxb_encoding_decode_t,
        data: *mut *const lxb_char_t,
        end: *const lxb_char_t,
    ) -> lxb_codepoint_t;
}
pub type size_t = usize;
pub type __int8_t = i8;
pub type __uint32_t = u32;
pub type int8_t = __int8_t;
pub type uint32_t = __uint32_t;
pub type lxb_codepoint_t = uint32_t;
pub type lxb_char_t = ::core::ffi::c_uchar;
pub type lxb_status_t = ::core::ffi::c_uint;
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
    pub u: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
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
#[no_mangle]
pub static mut lxb_encoding_res_map: [lxb_encoding_data_t; 43] = unsafe {
    [
        lxb_encoding_data {
            encoding: LXB_ENCODING_DEFAULT,
            encode: Some(
                lxb_encoding_encode_default
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_default
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_default_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_default_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"DEFAULT\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_AUTO,
            encode: Some(
                lxb_encoding_encode_auto
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_auto
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_auto_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_auto_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"AUTO\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_UNDEFINED,
            encode: Some(
                lxb_encoding_encode_undefined
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_undefined
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_undefined_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_undefined_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_BIG5,
            encode: Some(
                lxb_encoding_encode_big5
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_big5
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_big5_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_big5_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"Big5\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_EUC_JP,
            encode: Some(
                lxb_encoding_encode_euc_jp
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_euc_jp
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_euc_jp_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_euc_jp_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"EUC-JP\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_EUC_KR,
            encode: Some(
                lxb_encoding_encode_euc_kr
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_euc_kr
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_euc_kr_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_euc_kr_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"EUC-KR\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_GBK,
            encode: Some(
                lxb_encoding_encode_gbk
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_gbk
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_gbk_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_gbk_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"GBK\0" as *const u8 as *const ::core::ffi::c_char as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_IBM866,
            encode: Some(
                lxb_encoding_encode_ibm866
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_ibm866
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_ibm866_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_ibm866_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"IBM866\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_ISO_2022_JP,
            encode: Some(
                lxb_encoding_encode_iso_2022_jp
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_iso_2022_jp
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_iso_2022_jp_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_iso_2022_jp_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"ISO-2022-JP\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_ISO_8859_10,
            encode: Some(
                lxb_encoding_encode_iso_8859_10
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_iso_8859_10
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_iso_8859_10_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_iso_8859_10_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"ISO-8859-10\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_ISO_8859_13,
            encode: Some(
                lxb_encoding_encode_iso_8859_13
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_iso_8859_13
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_iso_8859_13_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_iso_8859_13_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"ISO-8859-13\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_ISO_8859_14,
            encode: Some(
                lxb_encoding_encode_iso_8859_14
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_iso_8859_14
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_iso_8859_14_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_iso_8859_14_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"ISO-8859-14\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_ISO_8859_15,
            encode: Some(
                lxb_encoding_encode_iso_8859_15
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_iso_8859_15
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_iso_8859_15_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_iso_8859_15_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"ISO-8859-15\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_ISO_8859_16,
            encode: Some(
                lxb_encoding_encode_iso_8859_16
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_iso_8859_16
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_iso_8859_16_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_iso_8859_16_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"ISO-8859-16\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_ISO_8859_2,
            encode: Some(
                lxb_encoding_encode_iso_8859_2
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_iso_8859_2
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_iso_8859_2_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_iso_8859_2_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"ISO-8859-2\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_ISO_8859_3,
            encode: Some(
                lxb_encoding_encode_iso_8859_3
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_iso_8859_3
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_iso_8859_3_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_iso_8859_3_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"ISO-8859-3\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_ISO_8859_4,
            encode: Some(
                lxb_encoding_encode_iso_8859_4
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_iso_8859_4
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_iso_8859_4_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_iso_8859_4_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"ISO-8859-4\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_ISO_8859_5,
            encode: Some(
                lxb_encoding_encode_iso_8859_5
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_iso_8859_5
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_iso_8859_5_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_iso_8859_5_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"ISO-8859-5\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_ISO_8859_6,
            encode: Some(
                lxb_encoding_encode_iso_8859_6
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_iso_8859_6
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_iso_8859_6_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_iso_8859_6_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"ISO-8859-6\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_ISO_8859_7,
            encode: Some(
                lxb_encoding_encode_iso_8859_7
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_iso_8859_7
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_iso_8859_7_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_iso_8859_7_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"ISO-8859-7\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_ISO_8859_8,
            encode: Some(
                lxb_encoding_encode_iso_8859_8
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_iso_8859_8
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_iso_8859_8_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_iso_8859_8_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"ISO-8859-8\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_ISO_8859_8_I,
            encode: Some(
                lxb_encoding_encode_iso_8859_8_i
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_iso_8859_8_i
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_iso_8859_8_i_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_iso_8859_8_i_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"ISO-8859-8-I\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_KOI8_R,
            encode: Some(
                lxb_encoding_encode_koi8_r
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_koi8_r
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_koi8_r_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_koi8_r_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"KOI8-R\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_KOI8_U,
            encode: Some(
                lxb_encoding_encode_koi8_u
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_koi8_u
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_koi8_u_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_koi8_u_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"KOI8-U\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_SHIFT_JIS,
            encode: Some(
                lxb_encoding_encode_shift_jis
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_shift_jis
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_shift_jis_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_shift_jis_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"Shift_JIS\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_UTF_16BE,
            encode: Some(
                lxb_encoding_encode_utf_16be
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_utf_16be
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_utf_16be_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_utf_16be_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"UTF-16BE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_UTF_16LE,
            encode: Some(
                lxb_encoding_encode_utf_16le
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_utf_16le
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_utf_16le_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_utf_16le_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"UTF-16LE\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_UTF_8,
            encode: Some(
                lxb_encoding_encode_utf_8
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_utf_8
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_utf_8_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_utf_8_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"UTF-8\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_GB18030,
            encode: Some(
                lxb_encoding_encode_gb18030
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_gb18030
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_gb18030_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_gb18030_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"gb18030\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_MACINTOSH,
            encode: Some(
                lxb_encoding_encode_macintosh
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_macintosh
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_macintosh_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_macintosh_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"macintosh\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_REPLACEMENT,
            encode: Some(
                lxb_encoding_encode_replacement
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_replacement
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_replacement_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_replacement_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"replacement\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_WINDOWS_1250,
            encode: Some(
                lxb_encoding_encode_windows_1250
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_windows_1250
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_windows_1250_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_windows_1250_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"windows-1250\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_WINDOWS_1251,
            encode: Some(
                lxb_encoding_encode_windows_1251
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_windows_1251
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_windows_1251_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_windows_1251_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"windows-1251\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_WINDOWS_1252,
            encode: Some(
                lxb_encoding_encode_windows_1252
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_windows_1252
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_windows_1252_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_windows_1252_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"windows-1252\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_WINDOWS_1253,
            encode: Some(
                lxb_encoding_encode_windows_1253
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_windows_1253
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_windows_1253_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_windows_1253_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"windows-1253\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_WINDOWS_1254,
            encode: Some(
                lxb_encoding_encode_windows_1254
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_windows_1254
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_windows_1254_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_windows_1254_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"windows-1254\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_WINDOWS_1255,
            encode: Some(
                lxb_encoding_encode_windows_1255
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_windows_1255
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_windows_1255_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_windows_1255_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"windows-1255\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_WINDOWS_1256,
            encode: Some(
                lxb_encoding_encode_windows_1256
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_windows_1256
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_windows_1256_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_windows_1256_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"windows-1256\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_WINDOWS_1257,
            encode: Some(
                lxb_encoding_encode_windows_1257
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_windows_1257
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_windows_1257_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_windows_1257_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"windows-1257\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_WINDOWS_1258,
            encode: Some(
                lxb_encoding_encode_windows_1258
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_windows_1258
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_windows_1258_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_windows_1258_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"windows-1258\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_WINDOWS_874,
            encode: Some(
                lxb_encoding_encode_windows_874
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_windows_874
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_windows_874_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_windows_874_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"windows-874\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_X_MAC_CYRILLIC,
            encode: Some(
                lxb_encoding_encode_x_mac_cyrillic
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_x_mac_cyrillic
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_x_mac_cyrillic_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_x_mac_cyrillic_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"x-mac-cyrillic\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
        lxb_encoding_data {
            encoding: LXB_ENCODING_X_USER_DEFINED,
            encode: Some(
                lxb_encoding_encode_x_user_defined
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *const lxb_codepoint_t,
                        *const lxb_codepoint_t,
                    ) -> lxb_status_t,
            ),
            decode: Some(
                lxb_encoding_decode_x_user_defined
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_status_t,
            ),
            encode_single: Some(
                lxb_encoding_encode_x_user_defined_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_encode_t,
                        *mut *mut lxb_char_t,
                        *const lxb_char_t,
                        lxb_codepoint_t,
                    ) -> int8_t,
            ),
            decode_single: Some(
                lxb_encoding_decode_x_user_defined_single
                    as unsafe extern "C" fn(
                        *mut lxb_encoding_decode_t,
                        *mut *const lxb_char_t,
                        *const lxb_char_t,
                    ) -> lxb_codepoint_t,
            ),
            name: b"x-user-defined\0" as *const u8 as *const ::core::ffi::c_char
                as *mut lxb_char_t,
        },
    ]
};
#[no_mangle]
pub static mut lxb_encoding_res_shs_entities: [lexbor_shs_entry_t; 220] = [lexbor_shs_entry_t {
    key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
    value: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    key_len: 0,
    next: 0,
}; 220];
unsafe extern "C" fn run_static_initializers() {
    lxb_encoding_res_shs_entities = [
        lexbor_shs_entry_t {
            key: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            value: NULL,
            key_len: 202 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"koi8\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(22 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 4 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso8859-2\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(14 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-2\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(14 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 15 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso88592\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(14 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 8 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"gb2312\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(6 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 17 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"gb_2312\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(6 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 28 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"euc-jp\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(4 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 30 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"gb_2312-80\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(6 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ecma-114\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(18 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 37 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ibm819\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(33 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 39 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-sjis\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(24 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 40 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso88599\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(35 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 42 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cp1254\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(35 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 43 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-ir-149\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(5 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 44 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-2\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(14 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"windows-31j\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(24 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cp1252\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(33 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csisolatin4\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(16 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 49 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-9:1989\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(35 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cp866\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(7 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cp1256\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(37 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"sjis\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(24 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 50 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"l6\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(9 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 51 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csmacintosh\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(29 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-cp1258\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(39 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csisolatin6\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(9 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"latin6\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(9 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 58 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csiso58gb231280\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(6 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"l2\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(14 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 61 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"euc-kr\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(5 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 31 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csgb2312\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(6 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"windows-1251\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(32 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"latin2\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(14 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 70 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso885914\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(11 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 73 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso8859-14\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(11 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 77 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-14\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(11 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ecma-118\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 38 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"elot_928\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csisolatin2\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(14 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"windows-1250\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(31 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-euc-jp\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(4 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"unicode-1-1-utf-8\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(27 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 17 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso8859-9\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(35 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-ir-109\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 45 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-9\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(35 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 46 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-9\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(35 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"koi\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(22 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"logical\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(21 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-2022-kr\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(30 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"replacement\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(30 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csibm866\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(7 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 52 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-cp1251\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(32 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-x-big5\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(3 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 83 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-2022-cn-ext\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(30 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ksc5601\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(5 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ksc_5601\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(5 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 90 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"hz-gb-2312\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(30 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"shift-jis\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(24 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 59 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"shift_jis\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(24 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cseuckr\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(5 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 91 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"greek8\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 62 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cp1258\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(39 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ibm866\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(7 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csiso2022kr\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(30 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso88596\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(18 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso8859-6\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(18 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-6\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(18 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 93 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-16\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(13 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"l9\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(12 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso88594\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(16 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"koi8-r\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(22 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 100 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"866\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(7 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso8859-4\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(16 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"windows-1253\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(34 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"l5\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(35 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"arabic\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(18 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 105 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-4\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(16 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 80 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"koi8-u\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(23 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 106 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"latin5\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(35 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 108 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-4\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(16 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 82 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"l1\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(33 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 117 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-ir-144\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(17 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-cp1255\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(36 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 84 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"windows-1252\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(33 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"latin1\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(33 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso88591\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(33 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso8859-1\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(33 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 122 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-ir-101\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(14 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 125 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-11\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(40 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csiso2022jp\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(8 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cskoi8r\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(22 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 92 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"dos-874\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(40 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-6\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(18 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 96 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"windows-874\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(40 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"utf-16\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(26 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 135 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-ir-126\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"asmo-708\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(18 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 136 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-ir-58\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(6 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 138 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-8\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(20 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 140 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"koi8_r\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(22 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-mac-cyrillic\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(41 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cp1251\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(32 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 144 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ansi_x3.4-1968\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(33 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-3:1988\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 146 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ks_c_5601-1987\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(5 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"sun_eu_greek\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csisolatin1\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(33 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"koi8-ru\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(23 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"chinese\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(6 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cp1253\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(34 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 154 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"visual\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(20 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 160 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csisolatincyrillic\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(17 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 18 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csiso88596e\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(18 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 161 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-6-e\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(18 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 162 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csisolatin3\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"windows-1255\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(36 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-cp1252\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(33 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csbig5\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(3 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 163 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cn-big5\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(3 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 166 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso8859-13\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(10 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 175 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-13\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(10 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 180 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso885911\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(40 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csisolatin5\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(35 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"us-ascii\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(33 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-1\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(33 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 128 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cp1257\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(38 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"l4\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(16 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-1\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(33 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 132 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"gbk\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(6 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 181 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-mac-roman\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(29 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"greek\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 187 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso8859-11\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(40 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cp819\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(33 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 191 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-mac-ukrainian\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(41 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"windows-1254\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(35 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso88598\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(20 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"big5-hkscs\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(3 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 192 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso8859-8\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(20 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-cp1253\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(34 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 193 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-ir-138\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(20 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 142 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csisolatingreek\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-8\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(20 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 143 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-ir-148\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(35 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"tis-620\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(40 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 145 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cyrillic\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(17 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-4:1988\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(16 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 147 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-5:1988\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(17 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 149 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ks_c_5601-1989\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(5 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-8:1988\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(20 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso88595\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(17 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso885915\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(12 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 194 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-gbk\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(6 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 195 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-15\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(12 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 203 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"utf-16be\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(25 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 155 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"utf-16le\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(26 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 157 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-2022-cn\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(30 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csisolatinarabic\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(18 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 16 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"windows-1257\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(38 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-user-defined\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(42 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 14 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-cp1256\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(37 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csiso88598e\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(20 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-8-e\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(20 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cp1255\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(36 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 165 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ms_kanji\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(24 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso88593\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso885913\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(10 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 170 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-cp1250\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(31 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csshiftjis\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(24 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"hebrew\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(20 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 204 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso8859-3\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ascii\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(33 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso885910\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(9 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso8859-10\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(9 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 205 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-10\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(9 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-3\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 177 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"ms932\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(24 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-3\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-6-i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(18 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 207 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"l3\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 2 as size_t,
            next: 208 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cseucpkdfmtjapanese\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(4 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 19 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"korean\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(5 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 185 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso88597\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"latin3\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(15 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 211 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-ir-157\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(9 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 212 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csiso88596i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(18 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 186 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csiso88598i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(21 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"latin4\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(16 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-2022-jp\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(8 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-2:1987\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(14 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 215 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csisolatinhebrew\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(20 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 16 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csksc56011987\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(5 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 13 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"windows-1256\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(37 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"csisolatin9\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(12 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso8859-5\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(17 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso8859-15\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(12 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 196 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-5\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(17 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 198 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-cp1254\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(35 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-5\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(17 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"cp1250\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(31 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 6 as size_t,
            next: 218 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"gb18030\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(28 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 7 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"utf8\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(27 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"utf-8\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(27 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 5 as size_t,
            next: 219 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-15\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(12 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"x-cp1257\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(38 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 8 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-ir-110\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(16 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 206 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-ir-100\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(33 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-8-i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(21 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"mac\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(29 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 3 as size_t,
            next: 209 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"big5\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(3 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 4 as size_t,
            next: 210 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"windows-1258\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(39 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 12 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso8859-7\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-ir-127\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(18 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 213 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso-8859-7\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 214 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-7\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 10 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-6:1987\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(18 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 216 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-7:1987\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(19 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 217 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"iso_8859-1:1987\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(33 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 15 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"windows-949\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(5 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 11 as size_t,
            next: 0 as size_t,
        },
        lexbor_shs_entry_t {
            key: b"macintosh\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            value: (&raw const lxb_encoding_res_map as *const lxb_encoding_data_t)
                .offset(29 as ::core::ffi::c_int as isize) as *const lxb_encoding_data_t
                as *mut ::core::ffi::c_void,
            key_len: 9 as size_t,
            next: 0 as size_t,
        },
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
