extern "C" {
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    static mbfl_language_japanese: mbfl_language;
    static mbfl_language_korean: mbfl_language;
    static mbfl_language_simplified_chinese: mbfl_language;
    static mbfl_language_traditional_chinese: mbfl_language;
    static mbfl_language_uni: mbfl_language;
    static mbfl_language_russian: mbfl_language;
    static mbfl_language_german: mbfl_language;
    static mbfl_language_ukrainian: mbfl_language;
    static mbfl_language_english: mbfl_language;
    static mbfl_language_armenian: mbfl_language;
    static mbfl_language_turkish: mbfl_language;
    static mbfl_language_neutral: mbfl_language;
}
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
pub type mbfl_no_language = ::core::ffi::c_int;
pub const mbfl_no_language_max: mbfl_no_language = 24;
pub const mbfl_no_language_turkish: mbfl_no_language = 23;
pub const mbfl_no_language_armenian: mbfl_no_language = 22;
pub const mbfl_no_language_ukrainian: mbfl_no_language = 21;
pub const mbfl_no_language_russian: mbfl_no_language = 20;
pub const mbfl_no_language_traditional_chinese: mbfl_no_language = 19;
pub const mbfl_no_language_simplified_chinese: mbfl_no_language = 18;
pub const mbfl_no_language_swedish: mbfl_no_language = 17;
pub const mbfl_no_language_portuguese: mbfl_no_language = 16;
pub const mbfl_no_language_polish: mbfl_no_language = 15;
pub const mbfl_no_language_dutch: mbfl_no_language = 14;
pub const mbfl_no_language_korean: mbfl_no_language = 13;
pub const mbfl_no_language_japanese: mbfl_no_language = 12;
pub const mbfl_no_language_italian: mbfl_no_language = 11;
pub const mbfl_no_language_french: mbfl_no_language = 10;
pub const mbfl_no_language_spanish: mbfl_no_language = 9;
pub const mbfl_no_language_greek: mbfl_no_language = 8;
pub const mbfl_no_language_estonian: mbfl_no_language = 7;
pub const mbfl_no_language_english: mbfl_no_language = 6;
pub const mbfl_no_language_german: mbfl_no_language = 5;
pub const mbfl_no_language_danish: mbfl_no_language = 4;
pub const mbfl_no_language_catalan: mbfl_no_language = 3;
pub const mbfl_no_language_min: mbfl_no_language = 2;
pub const mbfl_no_language_uni: mbfl_no_language = 1;
pub const mbfl_no_language_neutral: mbfl_no_language = 0;
pub const mbfl_no_language_invalid: mbfl_no_language = -1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _mbfl_language {
    pub no_language: mbfl_no_language,
    pub name: *const ::core::ffi::c_char,
    pub short_name: *const ::core::ffi::c_char,
    pub aliases: *mut *const ::core::ffi::c_char,
    pub mail_charset: mbfl_no_encoding,
    pub mail_header_encoding: mbfl_no_encoding,
    pub mail_body_encoding: mbfl_no_encoding,
}
pub type mbfl_language = _mbfl_language;
static mut mbfl_language_ptr_table: [*const mbfl_language; 13] = unsafe {
    [
        &raw const mbfl_language_uni,
        &raw const mbfl_language_japanese,
        &raw const mbfl_language_korean,
        &raw const mbfl_language_simplified_chinese,
        &raw const mbfl_language_traditional_chinese,
        &raw const mbfl_language_english,
        &raw const mbfl_language_german,
        &raw const mbfl_language_russian,
        &raw const mbfl_language_ukrainian,
        &raw const mbfl_language_armenian,
        &raw const mbfl_language_turkish,
        &raw const mbfl_language_neutral,
        ::core::ptr::null::<mbfl_language>(),
    ]
};
#[no_mangle]
pub unsafe extern "C" fn mbfl_name2language(
    mut name: *const ::core::ffi::c_char,
) -> *const mbfl_language {
    let mut language: *const mbfl_language = ::core::ptr::null::<mbfl_language>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(name.is_null()) {
        return ::core::ptr::null::<mbfl_language>();
    }
    i = 0 as ::core::ffi::c_int;
    loop {
        let fresh0 = i;
        i = i + 1;
        language = mbfl_language_ptr_table[fresh0 as usize];
        if php_zend_type_core::ptr_is_absent(language.is_null()) {
            break;
        }
        if strcasecmp((*language).name, name) == 0 as ::core::ffi::c_int {
            return language;
        }
    }
    i = 0 as ::core::ffi::c_int;
    loop {
        let fresh1 = i;
        i = i + 1;
        language = mbfl_language_ptr_table[fresh1 as usize];
        if php_zend_type_core::ptr_is_absent(language.is_null()) {
            break;
        }
        if strcasecmp((*language).short_name, name) == 0 as ::core::ffi::c_int {
            return language;
        }
    }
    i = 0 as ::core::ffi::c_int;
    loop {
        let fresh2 = i;
        i = i + 1;
        language = mbfl_language_ptr_table[fresh2 as usize];
        if php_zend_type_core::ptr_is_absent(language.is_null()) {
            break;
        }
        if php_zend_type_core::ptr_is_present((*language).aliases.is_null()) {
            j = 0 as ::core::ffi::c_int;
            while !(*(*language).aliases.offset(j as isize)).is_null() {
                if strcasecmp(*(*language).aliases.offset(j as isize), name)
                    == 0 as ::core::ffi::c_int
                {
                    return language;
                }
                j += 1;
            }
        }
    }
    return ::core::ptr::null::<mbfl_language>();
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_no2language(
    mut no_language: mbfl_no_language,
) -> *const mbfl_language {
    let mut language: *const mbfl_language = ::core::ptr::null::<mbfl_language>();
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    loop {
        let fresh3 = i;
        i = i + 1;
        language = mbfl_language_ptr_table[fresh3 as usize];
        if php_zend_type_core::ptr_is_absent(language.is_null()) {
            break;
        }
        if (*language).no_language as ::core::ffi::c_int == no_language as ::core::ffi::c_int {
            return language;
        }
    }
    return ::core::ptr::null::<mbfl_language>();
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_name2no_language(
    mut name: *const ::core::ffi::c_char,
) -> mbfl_no_language {
    let mut language: *const mbfl_language = ::core::ptr::null::<mbfl_language>();
    language = mbfl_name2language(name);
    if php_zend_type_core::ptr_is_absent(language.is_null()) {
        return mbfl_no_language_invalid;
    } else {
        return (*language).no_language;
    };
}
#[no_mangle]
pub unsafe extern "C" fn mbfl_no_language2name(
    mut no_language: mbfl_no_language,
) -> *const ::core::ffi::c_char {
    let mut language: *const mbfl_language = ::core::ptr::null::<mbfl_language>();
    language = mbfl_no2language(no_language);
    if php_zend_type_core::ptr_is_absent(language.is_null()) {
        return b"\0" as *const u8 as *const ::core::ffi::c_char;
    } else {
        return (*language).name;
    };
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
