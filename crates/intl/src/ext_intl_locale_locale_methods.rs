// Round 519 stage 2: hand translation of
// ext/intl/locale/locale_methods.cpp (21 locale_* functions;
// C++ has no c2rust path, bind ICU 74 via its C API
// uloc_*/uenum_*/ures_*_74, never compile/link ext/intl C++
// as-is). Structure, grandfathered-tag tables and error paths
// mirror upstream.

use crate::ext_intl_stage2_common::*;
extern "C" { fn zend_alter_ini_entry(name: *mut zend_string, new_value: *mut zend_string, modify_type: ::core::ffi::c_int, stage: ::core::ffi::c_int) -> ::core::ffi::c_int; }

pub type UEnumeration = php_zend_layout::Uenumeration;

const LOC_LANG_TAG: &[u8] = b"language\0";
const LOC_SCRIPT_TAG: &[u8] = b"script\0";
const LOC_REGION_TAG: &[u8] = b"region\0";
const LOC_VARIANT_TAG: &[u8] = b"variant\0";
const LOC_EXTLANG_TAG: &[u8] = b"extlang\0";
const LOC_GRANDFATHERED_LANG_TAG: &[u8] = b"grandfathered\0";
const LOC_PRIVATE_TAG: &[u8] = b"private\0";
const LOC_CANONICALIZE_TAG: &[u8] = b"canonicalize\0";
const DISP_NAME: &[u8] = b"name\0";
const MAX_NO_VARIANT: i32 = 15;
const MAX_NO_EXTLANG: i32 = 3;
const MAX_NO_PRIVATE: i32 = 15;
const LOC_NOT_FOUND: i32 = 1;
const ULOC_FULLNAME_CAPACITY: usize = 157;

static LOC_GRANDFATHERED: &[&[u8]] = &[
    b"art-lojban\0", b"cel-gaulish\0", b"en-GB-oed\0", b"i-ami\0", b"i-bnn\0",
    b"i-default\0", b"i-enochian\0", b"i-hak\0", b"i-klingon\0", b"i-lux\0",
    b"i-mingo\0", b"i-navajo\0", b"i-pwn\0", b"i-tao\0", b"i-tay\0", b"i-tsu\0",
    b"no-bok\0", b"no-nyn\0", b"sgn-BE-FR\0", b"sgn-BE-NL\0", b"sgn-BR\0",
    b"sgn-CH-DE\0", b"sgn-CO\0", b"sgn-DE\0", b"sgn-DK\0", b"sgn-ES\0", b"sgn-FR\0",
    b"sgn-GB\0", b"sgn-GR\0", b"sgn-IE\0", b"sgn-IT\0", b"sgn-JP\0", b"sgn-MX\0",
    b"sgn-NI\0", b"sgn-NL\0", b"sgn-NO\0", b"sgn-PT\0", b"sgn-SE\0", b"sgn-US\0",
    b"sgn-ZA\0", b"zh-cmn\0", b"zh-cmn-Hans\0", b"zh-cmn-Hant\0", b"zh-gan\0",
    b"zh-guoyu\0", b"zh-hakka\0", b"zh-min\0", b"zh-min-nan\0", b"zh-wuu\0",
    b"zh-xiang\0",
];
static LOC_PREFERRED_GRANDFATHERED: &[Option<&[u8]>] = &[
    Some(b"jbo\0"), None, Some(b"en-GB-oxendict\0"), Some(b"ami\0"),
    Some(b"bnn\0"), None, None, Some(b"hak\0"), Some(b"tlh\0"), Some(b"lb\0"),
    None, Some(b"nv\0"), Some(b"pwn\0"), Some(b"tao\0"), Some(b"tay\0"),
    Some(b"tsu\0"), Some(b"nb\0"), Some(b"nn\0"), Some(b"sfb\0"), Some(b"vgt\0"),
    Some(b"bzs\0"), Some(b"sgg\0"), Some(b"csn\0"), Some(b"gsg\0"), Some(b"dsl\0"),
    Some(b"ssp\0"), Some(b"fsl\0"), Some(b"bfi\0"), Some(b"gss\0"), Some(b"isg\0"),
    Some(b"ise\0"), Some(b"jsl\0"), Some(b"mfs\0"), Some(b"ncs\0"), Some(b"dse\0"),
    Some(b"nsl\0"), Some(b"psr\0"), Some(b"swl\0"), Some(b"ase\0"), Some(b"sfs\0"),
    Some(b"cmn\0"), Some(b"cmn-Hans\0"), Some(b"cmn-Hant\0"), Some(b"gan\0"),
    Some(b"cmn\0"), Some(b"hak\0"), None, Some(b"nan\0"), Some(b"wuu\0"),
    Some(b"hsn\0"), None,
];

extern "C" {
    #[link_name = "uloc_getDefault_74"]
    fn uloc_getDefault() -> *const ::core::ffi::c_char;
    #[link_name = "uloc_getLanguage_74"]
    fn uloc_getLanguage(
        locale_id: *const ::core::ffi::c_char,
        language: *mut ::core::ffi::c_char,
        language_capacity: i32,
        err: *mut UErrorCode,
    ) -> i32;
    #[link_name = "uloc_getScript_74"]
    fn uloc_getScript(
        locale_id: *const ::core::ffi::c_char,
        script: *mut ::core::ffi::c_char,
        script_capacity: i32,
        err: *mut UErrorCode,
    ) -> i32;
    #[link_name = "uloc_getCountry_74"]
    fn uloc_getCountry(
        locale_id: *const ::core::ffi::c_char,
        country: *mut ::core::ffi::c_char,
        country_capacity: i32,
        err: *mut UErrorCode,
    ) -> i32;
    #[link_name = "uloc_getVariant_74"]
    fn uloc_getVariant(
        locale_id: *const ::core::ffi::c_char,
        variant: *mut ::core::ffi::c_char,
        variant_capacity: i32,
        err: *mut UErrorCode,
    ) -> i32;
    #[link_name = "uloc_canonicalize_74"]
    fn uloc_canonicalize(
        locale_id: *const ::core::ffi::c_char,
        name: *mut ::core::ffi::c_char,
        name_capacity: i32,
        err: *mut UErrorCode,
    ) -> i32;
    #[link_name = "uloc_getDisplayLanguage_74"]
    fn uloc_getDisplayLanguage(
        locale: *const ::core::ffi::c_char,
        display_locale: *const ::core::ffi::c_char,
        language: *mut u16,
        language_capacity: i32,
        err: *mut UErrorCode,
    ) -> i32;
    #[link_name = "uloc_getDisplayScript_74"]
    fn uloc_getDisplayScript(
        locale: *const ::core::ffi::c_char,
        display_locale: *const ::core::ffi::c_char,
        script: *mut u16,
        script_capacity: i32,
        err: *mut UErrorCode,
    ) -> i32;
    #[link_name = "uloc_getDisplayCountry_74"]
    fn uloc_getDisplayCountry(
        locale: *const ::core::ffi::c_char,
        display_locale: *const ::core::ffi::c_char,
        country: *mut u16,
        country_capacity: i32,
        err: *mut UErrorCode,
    ) -> i32;
    #[link_name = "uloc_getDisplayVariant_74"]
    fn uloc_getDisplayVariant(
        locale: *const ::core::ffi::c_char,
        display_locale: *const ::core::ffi::c_char,
        variant: *mut u16,
        variant_capacity: i32,
        err: *mut UErrorCode,
    ) -> i32;
    #[link_name = "uloc_getDisplayName_74"]
    fn uloc_getDisplayName(
        locale: *const ::core::ffi::c_char,
        display_locale: *const ::core::ffi::c_char,
        result: *mut u16,
        result_capacity: i32,
        err: *mut UErrorCode,
    ) -> i32;
    #[link_name = "uloc_openKeywords_74"]
    fn uloc_openKeywords(
        locale_id: *const ::core::ffi::c_char,
        err: *mut UErrorCode,
    ) -> *mut UEnumeration;
    #[link_name = "uloc_getKeywordValue_74"]
    fn uloc_getKeywordValue(
        locale_id: *const ::core::ffi::c_char,
        keyword_name: *const ::core::ffi::c_char,
        buffer: *mut ::core::ffi::c_char,
        buffer_capacity: i32,
        err: *mut UErrorCode,
    ) -> i32;
    #[link_name = "uenum_next_74"]
    fn uenum_next(
        en: *mut UEnumeration,
        result_length: *mut i32,
        status: *mut UErrorCode,
    ) -> *const ::core::ffi::c_char;
    #[link_name = "uenum_close_74"]
    fn uenum_close(en: *mut UEnumeration);
    #[link_name = "ures_openAvailableLocales_74"]
    fn ures_openAvailableLocales(
        path: *const ::core::ffi::c_char,
        status: *mut UErrorCode,
    ) -> *mut UEnumeration;
    #[link_name = "uloc_acceptLanguageFromHTTP_74"]
    fn uloc_acceptLanguageFromHTTP(
        result: *mut ::core::ffi::c_char,
        result_available: i32,
        out_result: *mut i32,
        http_accept_language: *const ::core::ffi::c_char,
        available_locales: *mut UEnumeration,
        err: *mut UErrorCode,
    ) -> i32;
    #[link_name = "uloc_isRightToLeft_74"]
    fn uloc_isRightToLeft(locale: *const ::core::ffi::c_char) -> i8;
    #[link_name = "uloc_addLikelySubtags_74"]
    fn uloc_addLikelySubtags(
        locale_id: *const ::core::ffi::c_char,
        maximized_locale_id: *mut ::core::ffi::c_char,
        maximized_locale_id_capacity: i32,
        err: *mut UErrorCode,
    ) -> i32;
    #[link_name = "uloc_minimizeSubtags_74"]
    fn uloc_minimizeSubtags(
        locale_id: *const ::core::ffi::c_char,
        minimized_locale_id: *mut ::core::ffi::c_char,
        minimized_locale_id_capacity: i32,
        err: *mut UErrorCode,
    ) -> i32;
}

fn cstr(b: &[u8]) -> *const ::core::ffi::c_char {
    b.as_ptr() as *const ::core::ffi::c_char
}
fn is_id_separator(a: u8) -> bool {
    a == b'_' || a == b'-'
}

// findOffset
fn find_offset(list: &[&[u8]], key: *const ::core::ffi::c_char) -> i16 {
    unsafe {
    for (i, item) in list.iter().enumerate() {
        if libc_strcasecmp(key, cstr(item)) == 0 {
            return i as i16;
        }
    }
    -1
    }
}

// getPreferredTag
fn get_preferred_tag(gf_tag: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char {
    unsafe {
    let gr_offset = find_offset(LOC_GRANDFATHERED, gf_tag);
    if php_zend_type_core::value_is_negative(gr_offset) {
        return ::core::ptr::null_mut();
    }
    if let Some(pref) = LOC_PREFERRED_GRANDFATHERED[gr_offset as usize] {
        _estrdup(cstr(pref))
    } else {
        _estrdup(cstr(LOC_GRANDFATHERED[gr_offset as usize]))
    }
    }
}

// getStrrtokenPos
fn get_strrtoken_pos(mut str_: *const ::core::ffi::c_char, saved_pos: i64) -> i64 {
    unsafe {
    let mut result: i64 = -1;
    let mut i = saved_pos - 1;
    while php_zend_type_core::value_is_nonnegative(i) {
        let c = *str_.wrapping_add(i as usize) as u8;
        if is_id_separator(c) || c == b'@' {
            if i >= 2 && is_id_separator(*str_.wrapping_add((i - 2) as usize) as u8) {
                result = i - 2;
            } else {
                result = i;
            }
            break;
        }
        i -= 1;
    }
    if result < 1 {
        result = -1;
    }
    result
    }
}

// getSingletonPos
fn get_singleton_pos(str_: *const ::core::ffi::c_char) -> i64 {
    unsafe {
    let mut result: i64 = -1;
    if php_zend_type_core::ptr_is_present(str_.is_null()) {
        let len = libc_strlen(str_);
        if php_zend_type_core::value_is_positive(len) {
            for i in 0..len {
                if is_id_separator(*str_.add(i) as u8) {
                    if php_zend_type_core::value_is_one(i) {
                        result = 0;
                        break;
                    } else if i + 2 < len && is_id_separator(*str_.add(i + 2) as u8) {
                        result = (i + 1) as i64;
                        break;
                    }
                }
            }
        }
    }
    result
    }
}

/// PHP_FUNCTION(locale_get_default)
pub fn zif_locale_get_default(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let d = intl_locale_get_default();
    retval_stringl(return_value, d, libc_strlen(d));
    }
}

/// PHP_FUNCTION(locale_set_default)
pub fn zif_locale_set_default(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut locale_name: *mut zend_string = ::core::ptr::null_mut();
    let mut default_locale: *const ::core::ffi::c_char = ::core::ptr::null();
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"P\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut locale_name,
    ) == FAILURE
    {
        return;
    }
    if zstr_len(locale_name) == 0 {
        default_locale = uloc_getDefault();
        locale_name = zend_string_init(default_locale, libc_strlen(default_locale), false);
    }
    let ini_name = zend_string_init(
        b"intl.default_locale\0".as_ptr() as *const ::core::ffi::c_char,
        19,
        false,
    );
    // PHP_INI_USER (1<<0), PHP_INI_STAGE_RUNTIME (1<<4)
    zend_alter_ini_entry(ini_name, locale_name, 1, 1 << 4);
    zend_string_release_ex(ini_name, false);
    if php_zend_type_core::ptr_is_present(default_locale.is_null()) {
        zend_string_release_ex(locale_name, false);
    }
    retval_bool(&mut *(return_value), true);
    }
}

// get_icu_value_internal: result 0 error, 1 success, -1 no value
fn get_icu_value_internal(
    loc_name: *const ::core::ffi::c_char,
    tag_name: &[u8],
    result: &mut i32,
    from_parse_locale: i32,
) -> *mut zend_string {
    unsafe {
    let mut tag_value: *mut zend_string = ::core::ptr::null_mut();
    let mut mod_loc_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut buflen: i32 = 512;
    let mut status: UErrorCode = U_ZERO_ERROR;

    if libc_strlen(loc_name) > 156 {
        return ::core::ptr::null_mut();
    }
    if libc_strcmp(cstr(tag_name), cstr(LOC_CANONICALIZE_TAG)) != 0 {
        let gr_offset = find_offset(LOC_GRANDFATHERED, loc_name);
        if php_zend_type_core::value_is_nonnegative(gr_offset) {
            if libc_strcmp(cstr(tag_name), cstr(LOC_LANG_TAG)) == 0 {
                return zend_string_init(loc_name, libc_strlen(loc_name), false);
            } else {
                return ::core::ptr::null_mut();
            }
        }
        if php_zend_type_core::value_is_one(from_parse_locale) {
            if libc_strcmp(cstr(tag_name), cstr(LOC_LANG_TAG)) == 0 {
                let s0 = *loc_name as u8;
                if libc_strlen(loc_name) > 1
                    && (s0 == b'x' || s0 == b'X' || s0 == b'i' || s0 == b'I')
                    && is_id_separator(*loc_name.add(1) as u8)
                {
                    return zend_string_init(loc_name, libc_strlen(loc_name), false);
                }
            }
            let singleton_pos = get_singleton_pos(loc_name);
            if php_zend_type_core::value_is_zero(singleton_pos) {
                return ::core::ptr::null_mut();
            } else if php_zend_type_core::value_is_positive(singleton_pos) {
                mod_loc_name = _estrndup(loc_name, (singleton_pos - 1) as usize);
            }
        }
    }
    if php_zend_type_core::ptr_is_absent(mod_loc_name.is_null()) {
        mod_loc_name = _estrdup(loc_name);
    }
    loop {
        if php_zend_type_core::ptr_is_present(tag_value.is_null()) {
            tag_value = zend_string_realloc(tag_value, buflen as usize, false);
        } else {
            tag_value = zend_string_alloc(buflen as usize, false);
        }
        let tag_value_len = buflen;
        if libc_strcmp(cstr(tag_name), cstr(LOC_SCRIPT_TAG)) == 0 {
            buflen = uloc_getScript(mod_loc_name, zstr_val(tag_value), tag_value_len, &raw mut status);
        }
        if libc_strcmp(cstr(tag_name), cstr(LOC_LANG_TAG)) == 0 {
            buflen = uloc_getLanguage(mod_loc_name, zstr_val(tag_value), tag_value_len, &raw mut status);
        }
        if libc_strcmp(cstr(tag_name), cstr(LOC_REGION_TAG)) == 0 {
            buflen = uloc_getCountry(mod_loc_name, zstr_val(tag_value), tag_value_len, &raw mut status);
        }
        if libc_strcmp(cstr(tag_name), cstr(LOC_VARIANT_TAG)) == 0 {
            buflen = uloc_getVariant(mod_loc_name, zstr_val(tag_value), tag_value_len, &raw mut status);
        }
        if libc_strcmp(cstr(tag_name), cstr(LOC_CANONICALIZE_TAG)) == 0 {
            buflen = uloc_canonicalize(mod_loc_name, zstr_val(tag_value), tag_value_len, &raw mut status);
        }
        if status > U_ZERO_ERROR {
            if status == U_BUFFER_OVERFLOW_ERROR {
                status = U_ZERO_ERROR;
                buflen += 1;
                continue;
            }
            *result = 0;
            if php_zend_type_core::ptr_is_present(tag_value.is_null()) {
                zend_string_release_ex(tag_value, false);
            }
            if php_zend_type_core::ptr_is_present(mod_loc_name.is_null()) {
                _efree(mod_loc_name as *mut ::core::ffi::c_void);
            }
            return ::core::ptr::null_mut();
        }
        if buflen <= tag_value_len {
            break;
        }
    }
    if php_zend_type_core::value_is_zero(buflen) {
        *result = -1;
        if php_zend_type_core::ptr_is_present(tag_value.is_null()) {
            zend_string_release_ex(tag_value, false);
        }
        if php_zend_type_core::ptr_is_present(mod_loc_name.is_null()) {
            _efree(mod_loc_name as *mut ::core::ffi::c_void);
        }
        return ::core::ptr::null_mut();
    } else {
        *result = 1;
    }
    if php_zend_type_core::ptr_is_present(mod_loc_name.is_null()) {
        _efree(mod_loc_name as *mut ::core::ffi::c_void);
    }
    zstr_set_len(tag_value, libc_strlen(zstr_val(tag_value)));
    tag_value
    }
}

// get_icu_value_src_php
fn get_icu_value_src_php(
    tag_name: &[u8],
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut loc_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut loc_name_len: usize = 0;
    let mut result: i32 = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"p\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut loc_name,
        &raw mut loc_name_len,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::value_is_zero(loc_name_len) {
        loc_name = intl_locale_get_default() as *mut ::core::ffi::c_char;
        loc_name_len = libc_strlen(loc_name);
    }
    if intl_check_locale_len(loc_name_len) {
        retval_null(&mut *(return_value));
        return;
    }
    let tag_value = get_icu_value_internal(loc_name, tag_name, &mut result, 0);
    if result == -1 {
        if php_zend_type_core::ptr_is_present(tag_value.is_null()) {
            zend_string_release_ex(tag_value, false);
        }
        retval_empty_string(return_value);
        return;
    }
    if php_zend_type_core::ptr_is_present(tag_value.is_null()) {
        retval_str(return_value, tag_value);
        return;
    }
    if php_zend_type_core::value_is_zero(result) {
        // upstream: spprintf "unable to get locale %s", status is 0
        let mut msg = Vec::new();
        msg.extend_from_slice(b"unable to get locale ");
        msg.extend_from_slice(&tag_name[..tag_name.len() - 1]);
        msg.push(0);
        intl_error_set(
            ::core::ptr::null_mut(),
            U_ZERO_ERROR,
            msg.as_ptr() as *const ::core::ffi::c_char,
        );
        retval_null(&mut *(return_value));
    }
    }
}

/// PHP_FUNCTION(locale_get_script)
pub fn zif_locale_get_script(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    get_icu_value_src_php(LOC_SCRIPT_TAG, execute_data, return_value);
    }
}
/// PHP_FUNCTION(locale_get_region)
pub fn zif_locale_get_region(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    get_icu_value_src_php(LOC_REGION_TAG, execute_data, return_value);
    }
}
/// PHP_FUNCTION(locale_get_primary_language)
pub fn zif_locale_get_primary_language(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    get_icu_value_src_php(LOC_LANG_TAG, execute_data, return_value);
    }
}
/// PHP_FUNCTION(locale_canonicalize)
pub fn zif_locale_canonicalize(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    get_icu_value_src_php(LOC_CANONICALIZE_TAG, execute_data, return_value);
    }
}

// get_icu_disp_value_src_php
fn get_icu_disp_value_src_php(
    tag_name: &[u8],
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut loc_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut loc_name_len: usize = 0;
    let mut disp_loc_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut disp_loc_name_len: usize = 0;
    let mut free_loc_name = false;
    let mut disp_name: *mut u16 = ::core::ptr::null_mut();
    let mut mod_loc_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut buflen: i32 = 512;
    let mut status: UErrorCode = U_ZERO_ERROR;

    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"p|p!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut loc_name,
        &raw mut loc_name_len,
        &raw mut disp_loc_name,
        &raw mut disp_loc_name_len,
    ) == FAILURE
    {
        return;
    }
    // "p!" sets disp_loc_name=NULL when null was passed
    if loc_name_len > ULOC_FULLNAME_CAPACITY {
        intl_error_set(
            ::core::ptr::null_mut(),
            U_ILLEGAL_ARGUMENT_ERROR,
            b"name too long\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    if php_zend_type_core::value_is_zero(loc_name_len) {
        loc_name = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    if libc_strcmp(cstr(tag_name), cstr(DISP_NAME)) != 0 {
        let gr_offset = find_offset(LOC_GRANDFATHERED, loc_name);
        if php_zend_type_core::value_is_nonnegative(gr_offset) {
            if libc_strcmp(cstr(tag_name), cstr(LOC_LANG_TAG)) == 0 {
                mod_loc_name = get_preferred_tag(loc_name);
            } else {
                retval_bool(&mut *(return_value), false);
                return;
            }
        }
    }
    if php_zend_type_core::ptr_is_absent(mod_loc_name.is_null()) {
        mod_loc_name = _estrdup(loc_name);
    }
    if php_zend_type_core::ptr_is_absent(disp_loc_name.is_null()) {
        disp_loc_name = _estrdup(intl_locale_get_default());
        free_loc_name = true;
    }
    loop {
        disp_name = _erealloc(
            disp_name as *mut ::core::ffi::c_void,
            buflen as usize * 2,
        ) as *mut u16;
        let disp_name_len = buflen;
        if libc_strcmp(cstr(tag_name), cstr(LOC_LANG_TAG)) == 0 {
            buflen = uloc_getDisplayLanguage(mod_loc_name, disp_loc_name, disp_name, disp_name_len, &raw mut status);
        } else if libc_strcmp(cstr(tag_name), cstr(LOC_SCRIPT_TAG)) == 0 {
            buflen = uloc_getDisplayScript(mod_loc_name, disp_loc_name, disp_name, disp_name_len, &raw mut status);
        } else if libc_strcmp(cstr(tag_name), cstr(LOC_REGION_TAG)) == 0 {
            buflen = uloc_getDisplayCountry(mod_loc_name, disp_loc_name, disp_name, disp_name_len, &raw mut status);
        } else if libc_strcmp(cstr(tag_name), cstr(LOC_VARIANT_TAG)) == 0 {
            buflen = uloc_getDisplayVariant(mod_loc_name, disp_loc_name, disp_name, disp_name_len, &raw mut status);
        } else if libc_strcmp(cstr(tag_name), cstr(DISP_NAME)) == 0 {
            buflen = uloc_getDisplayName(mod_loc_name, disp_loc_name, disp_name, disp_name_len, &raw mut status);
        }
        if status > U_ZERO_ERROR {
            if status == U_BUFFER_OVERFLOW_ERROR {
                status = U_ZERO_ERROR;
                continue;
            }
            let mut msg = Vec::new();
            msg.extend_from_slice(b"unable to get locale ");
            msg.extend_from_slice(&tag_name[..tag_name.len() - 1]);
            msg.push(0);
            intl_error_set(
                ::core::ptr::null_mut(),
                status,
                msg.as_ptr() as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(disp_name.is_null()) {
                _efree(disp_name as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::ptr_is_present(mod_loc_name.is_null()) {
                _efree(mod_loc_name as *mut ::core::ffi::c_void);
            }
            if free_loc_name {
                _efree(disp_loc_name as *mut ::core::ffi::c_void);
            }
            retval_bool(&mut *(return_value), false);
            return;
        }
        if buflen <= disp_name_len {
            break;
        }
    }
    if php_zend_type_core::ptr_is_present(mod_loc_name.is_null()) {
        _efree(mod_loc_name as *mut ::core::ffi::c_void);
    }
    if free_loc_name {
        _efree(disp_loc_name as *mut ::core::ffi::c_void);
    }
    let u8str = intl_convert_utf16_to_utf8(disp_name, buflen, &raw mut status);
    _efree(disp_name as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_absent(u8str.is_null()) {
        let mut msg = Vec::new();
        msg.extend_from_slice(b"error converting display name for ");
        msg.extend_from_slice(&tag_name[..tag_name.len() - 1]);
        msg.extend_from_slice(b" to UTF-8\0");
        intl_error_set(
            ::core::ptr::null_mut(),
            status,
            msg.as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    retval_str(return_value, u8str);
    }
}

/// PHP_FUNCTION(locale_get_display_name)
pub fn zif_locale_get_display_name(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    get_icu_disp_value_src_php(DISP_NAME, execute_data, return_value);
    }
}
/// PHP_FUNCTION(locale_get_display_language)
pub fn zif_locale_get_display_language(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    get_icu_disp_value_src_php(LOC_LANG_TAG, execute_data, return_value);
    }
}
/// PHP_FUNCTION(locale_get_display_script)
pub fn zif_locale_get_display_script(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    get_icu_disp_value_src_php(LOC_SCRIPT_TAG, execute_data, return_value);
    }
}
/// PHP_FUNCTION(locale_get_display_region)
pub fn zif_locale_get_display_region(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    get_icu_disp_value_src_php(LOC_REGION_TAG, execute_data, return_value);
    }
}
/// PHP_FUNCTION(locale_get_display_variant)
pub fn zif_locale_get_display_variant(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    get_icu_disp_value_src_php(LOC_VARIANT_TAG, execute_data, return_value);
    }
}

/// PHP_FUNCTION(locale_get_keywords)
pub fn zif_locale_get_keywords(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut loc_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut loc_name_len: usize = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"p\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut loc_name,
        &raw mut loc_name_len,
    ) == FAILURE
    {
        return;
    }
    if intl_check_locale_len(libc_strlen(loc_name)) {
        retval_null(&mut *(return_value));
        return;
    }
    if php_zend_type_core::value_is_zero(loc_name_len) {
        loc_name = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    let e = uloc_openKeywords(loc_name, &raw mut status);
    if php_zend_type_core::ptr_is_present(e.is_null()) {
        array_init(return_value);
        loop {
            let mut kw_key_len: i32 = 0;
            let kw_key = uenum_next(e, &raw mut kw_key_len, &raw mut status);
            if php_zend_type_core::ptr_is_absent(kw_key.is_null()) {
                break;
            }
            let mut kw_value_len: i32 = 100;
            let mut kw_value_str = zend_string_alloc(kw_value_len as usize, false);
            kw_value_len = uloc_getKeywordValue(
                loc_name,
                kw_key,
                zstr_val(kw_value_str),
                kw_value_len,
                &raw mut status,
            );
            if status == U_BUFFER_OVERFLOW_ERROR {
                status = U_ZERO_ERROR;
                kw_value_str = zend_string_extend(kw_value_str, kw_value_len as usize, false);
                kw_value_len = uloc_getKeywordValue(
                    loc_name,
                    kw_key,
                    zstr_val(kw_value_str),
                    kw_value_len + 1,
                    &raw mut status,
                );
            } else if status <= U_ZERO_ERROR {
                kw_value_str = zend_string_truncate(kw_value_str, kw_value_len as usize, false);
            }
            if status > U_ZERO_ERROR {
                intl_error_set(
                    ::core::ptr::null_mut(),
                    U_ILLEGAL_ARGUMENT_ERROR,
                    b"Error encountered while getting the keyword value for the keyword\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                );
                zend_string_efree(kw_value_str);
                zend_array_destroy((*return_value).value.arr);
                uenum_close(e);
                retval_bool(&mut *(return_value), false);
                return;
            }
            // add_assoc_str with explicit key length via _ex
            // (upstream add_assoc_str uses strlen(kw_key))
            add_assoc_str_ex(
                return_value,
                kw_key,
                libc_strlen(kw_key),
                kw_value_str,
            );
        }
    }
    uenum_close(e);
    }
}

// append_key_value (smart_str -> Vec<u8>)
fn append_key_value(
    loc_name: &mut Vec<u8>,
    hash_arr: *const zend_array,
    key_name: &[u8],
) -> i32 {
    unsafe {
    let ele_value =
        zend_hash_str_find_deref(hash_arr, cstr(key_name), key_name.len() - 1);
    if php_zend_type_core::ptr_is_present(ele_value.is_null()) {
        if (*ele_value).u1 & 0xff != IS_STRING {
            return FAILURE;
        }
        if libc_strcmp(cstr(key_name), cstr(LOC_LANG_TAG)) != 0
            && libc_strcmp(cstr(key_name), cstr(LOC_GRANDFATHERED_LANG_TAG)) != 0
        {
            loc_name.push(b'_');
        }
        let s = (*ele_value).value.str_0;
        loc_name.extend_from_slice(::core::slice::from_raw_parts(
            zstr_val(s) as *const u8,
            zstr_len(s),
        ));
        return SUCCESS;
    }
    LOC_NOT_FOUND
    }
}

// add_prefix
fn add_prefix(loc_name: &mut Vec<u8>, key_name: &[u8]) {
    if key_name.len() >= 7 && &key_name[..7] == b"private" {
        loc_name.extend_from_slice(b"_x");
    }
}

// append_multiple_key_values
fn append_multiple_key_values(
    loc_name: &mut Vec<u8>,
    hash_arr: *const zend_array,
    key_name: &[u8],
) -> i32 {
    unsafe {
    let ele_value =
        zend_hash_str_find_deref(hash_arr, cstr(key_name), key_name.len() - 1);
    if php_zend_type_core::ptr_is_present(ele_value.is_null()) {
        if (*ele_value).u1 & 0xff == IS_STRING {
            add_prefix(loc_name, key_name);
            loc_name.push(b'_');
            let s = (*ele_value).value.str_0;
            loc_name.extend_from_slice(::core::slice::from_raw_parts(
                zstr_val(s) as *const u8,
                zstr_len(s),
            ));
            return SUCCESS;
        } else if (*ele_value).u1 & 0xff == IS_ARRAY {
            let arr = (*ele_value).value.arr;
            let mut is_first = 0;
            let mut failed = false;
            hash_foreach_val(arr, |data| {
                if failed {
                    return;
                }
                let data = zval_deref(data);
                if (*data).u1 & 0xff != IS_STRING {
                    failed = true;
                    return;
                }
                if php_zend_type_core::value_is_zero(is_first) {
                    add_prefix(loc_name, key_name);
                }
                is_first += 1;
                loc_name.push(b'_');
                let s = (*data).value.str_0;
                loc_name.extend_from_slice(::core::slice::from_raw_parts(
                    zstr_val(s) as *const u8,
                    zstr_len(s),
                ));
            });
            if failed {
                return FAILURE;
            }
            return SUCCESS;
        } else {
            return FAILURE;
        }
    }
    let max_value = if libc_strcmp(cstr(key_name), cstr(LOC_VARIANT_TAG)) == 0 {
        MAX_NO_VARIANT
    } else if libc_strcmp(cstr(key_name), cstr(LOC_EXTLANG_TAG)) == 0 {
        MAX_NO_EXTLANG
    } else if libc_strcmp(cstr(key_name), cstr(LOC_PRIVATE_TAG)) == 0 {
        MAX_NO_PRIVATE
    } else {
        0
    };
    let mut is_first = 0;
    for i in 0..max_value {
        let cur_key = format!("{}{}", ::core::str::from_utf8(&key_name[..key_name.len() - 1]).unwrap(), i);
        let ele_value = zend_hash_str_find_deref(
            hash_arr,
            cur_key.as_ptr() as *const ::core::ffi::c_char,
            cur_key.len(),
        );
        if php_zend_type_core::ptr_is_present(ele_value.is_null()) {
            if (*ele_value).u1 & 0xff != IS_STRING {
                return FAILURE;
            }
            if php_zend_type_core::value_is_zero(is_first) {
                add_prefix(loc_name, cur_key.as_bytes());
            }
            is_first += 1;
            loc_name.push(b'_');
            let s = (*ele_value).value.str_0;
            loc_name.extend_from_slice(::core::slice::from_raw_parts(
                zstr_val(s) as *const u8,
                zstr_len(s),
            ));
        }
    }
    SUCCESS
    }
}

// handleAppendResult
fn handle_append_result(result: i32) -> bool {
    unsafe {
    intl_error_reset(::core::ptr::null_mut());
    if result == FAILURE {
        intl_error_set(
            ::core::ptr::null_mut(),
            U_ILLEGAL_ARGUMENT_ERROR,
            b"parameter array element is not a string\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return false;
    }
    true
    }
}

/// PHP_FUNCTION(locale_compose)
pub fn zif_locale_compose(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut loc_name: Vec<u8> = Vec::new();
    let mut arr: *mut zval = ::core::ptr::null_mut();
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"a\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut arr,
    ) == FAILURE
    {
        return;
    }
    let hash_arr = (*arr).value.arr;
    if php_zend_type_core::ptr_is_absent(hash_arr.is_null()) || zend_hash_num_elements(&*(hash_arr)) == 0 {
        retval_bool(&mut *(return_value), false);
        return;
    }
    let mut result = append_key_value(&mut loc_name, hash_arr, LOC_GRANDFATHERED_LANG_TAG);
    if result == SUCCESS {
        retval_stringl(
            return_value,
            loc_name.as_ptr() as *const ::core::ffi::c_char,
            loc_name.len(),
        );
        return;
    }
    if !handle_append_result(result) {
        retval_bool(&mut *(return_value), false);
        return;
    }
    result = append_key_value(&mut loc_name, hash_arr, LOC_LANG_TAG);
    if result == LOC_NOT_FOUND {
        zend_argument_value_error(
            1,
            b"must contain a \"%s\" key\0".as_ptr() as *const ::core::ffi::c_char,
            cstr(LOC_LANG_TAG),
        );
        return;
    }
    if !handle_append_result(result) {
        retval_bool(&mut *(return_value), false);
        return;
    }
    for key in [LOC_EXTLANG_TAG, LOC_SCRIPT_TAG, LOC_REGION_TAG, LOC_VARIANT_TAG, LOC_PRIVATE_TAG] {
        result = if key == LOC_SCRIPT_TAG || key == LOC_REGION_TAG {
            append_key_value(&mut loc_name, hash_arr, key)
        } else {
            append_multiple_key_values(&mut loc_name, hash_arr, key)
        };
        if !handle_append_result(result) {
            retval_bool(&mut *(return_value), false);
            return;
        }
    }
    retval_stringl(
        return_value,
        loc_name.as_ptr() as *const ::core::ffi::c_char,
        loc_name.len(),
    );
    }
}

// get_private_subtags
fn get_private_subtags(loc_name: *const ::core::ffi::c_char) -> *mut zend_string {
    unsafe {
    if php_zend_type_core::ptr_is_present(loc_name.is_null()) {
        let mut len = libc_strlen(loc_name);
        if php_zend_type_core::value_is_positive(len) {
            let mut mod_loc_name = loc_name;
            loop {
                let singleton_pos = get_singleton_pos(mod_loc_name);
                if singleton_pos <= -1 {
                    break;
                }
                let c = *mod_loc_name.add(singleton_pos as usize) as u8;
                if c == b'x' || c == b'X' {
                    if singleton_pos as usize + 2 == len {
                        // ends with '-x-': NULL
                    } else {
                        return zend_string_init(
                            mod_loc_name.add(singleton_pos as usize + 2),
                            len - (singleton_pos as usize + 2),
                            false,
                        );
                    }
                    break;
                } else {
                    if singleton_pos as usize + 1 >= len {
                        break;
                    } else {
                        mod_loc_name = mod_loc_name.add(singleton_pos as usize + 1);
                        len = libc_strlen(mod_loc_name);
                    }
                }
            }
        }
    }
    ::core::ptr::null_mut()
    }
}

// php_strtok_r equivalent over "-_": returns tokens (slices of
// the mutable buffer, NUL-terminated in place like strtok).
fn strtok_tokens(buf: *mut ::core::ffi::c_char) -> Vec<*mut ::core::ffi::c_char> {
    unsafe {
    let mut tokens = Vec::new();
    let len = libc_strlen(buf);
    let mut i = 0usize;
    while i < len {
        // skip delimiters
        while i < len && is_id_separator(*buf.add(i) as u8) {
            *buf.add(i) = 0;
            i += 1;
        }
        if i >= len {
            break;
        }
        let start = i;
        while i < len && !is_id_separator(*buf.add(i) as u8) {
            i += 1;
        }
        if i < len {
            *buf.add(i) = 0;
            i += 1;
        }
        tokens.push(buf.add(start));
    }
    tokens
    }
}

// add_array_entry
fn add_array_entry(
    loc_name: *const ::core::ffi::c_char,
    hash_arr: *mut zval,
    key_name: &[u8],
) -> i32 {
    unsafe {
    let mut result: i32 = 0;
    let mut cur_result: i32 = 0;
    let key_value = if libc_strcmp(cstr(key_name), cstr(LOC_PRIVATE_TAG)) == 0 {
        result = 1;
        get_private_subtags(loc_name)
    } else {
        get_icu_value_internal(loc_name, key_name, &mut result, 1)
    };
    if libc_strcmp(cstr(key_name), cstr(LOC_PRIVATE_TAG)) == 0
        || libc_strcmp(cstr(key_name), cstr(LOC_VARIANT_TAG)) == 0
    {
        if php_zend_type_core::value_is_positive(result) && php_zend_type_core::ptr_is_present(key_value.is_null()) {
            let tokens = strtok_tokens(zstr_val(key_value));
            if !tokens.is_empty() {
                let mut cnt = 0;
                for (idx, token) in tokens.iter().enumerate() {
                    if php_zend_type_core::value_is_positive(idx) && libc_strlen(*token) <= 1 {
                        break;
                    }
                    let cur_key = format!(
                        "{}{}",
                        ::core::str::from_utf8(&key_name[..key_name.len() - 1]).unwrap(),
                        cnt
                    );
                    cnt += 1;
                    let mut key_z = cur_key.into_bytes();
                    key_z.push(0);
                    add_assoc_string(
                        hash_arr,
                        key_z.as_ptr() as *const ::core::ffi::c_char,
                        *token,
                    );
                }
            }
        }
        if php_zend_type_core::ptr_is_present(key_value.is_null()) {
            zend_string_release_ex(key_value, false);
        }
    } else {
        if php_zend_type_core::value_is_one(result) {
            add_assoc_str(hash_arr, cstr(key_name), key_value);
            cur_result = 1;
        } else if php_zend_type_core::ptr_is_present(key_value.is_null()) {
            zend_string_release_ex(key_value, false);
        }
    }
    cur_result
    }
}

/// PHP_FUNCTION(locale_parse)
pub fn zif_locale_parse(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut loc_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut loc_name_len: usize = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"p\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut loc_name,
        &raw mut loc_name_len,
    ) == FAILURE
    {
        return;
    }
    if intl_check_locale_len(libc_strlen(loc_name)) {
        retval_null(&mut *(return_value));
        return;
    }
    if php_zend_type_core::value_is_zero(loc_name_len) {
        loc_name = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    array_init(return_value);
    if find_offset(LOC_GRANDFATHERED, loc_name) >= 0 {
        add_assoc_string(return_value, cstr(LOC_GRANDFATHERED_LANG_TAG), loc_name);
    } else {
        add_array_entry(loc_name, return_value, LOC_LANG_TAG);
        add_array_entry(loc_name, return_value, LOC_SCRIPT_TAG);
        add_array_entry(loc_name, return_value, LOC_REGION_TAG);
        add_array_entry(loc_name, return_value, LOC_VARIANT_TAG);
        add_array_entry(loc_name, return_value, LOC_PRIVATE_TAG);
    }
    }
}

/// PHP_FUNCTION(locale_get_all_variants)
pub fn zif_locale_get_all_variants(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut loc_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut loc_name_len: usize = 0;
    let mut result: i32 = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"p\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut loc_name,
        &raw mut loc_name_len,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::value_is_zero(loc_name_len) {
        loc_name = intl_locale_get_default() as *mut ::core::ffi::c_char;
        loc_name_len = libc_strlen(loc_name);
    }
    if intl_check_locale_len(loc_name_len) {
        retval_null(&mut *(return_value));
        return;
    }
    array_init(return_value);
    if find_offset(LOC_GRANDFATHERED, loc_name) >= 0 {
        // Grandfathered Tag. No variants.
    } else {
        let variant = get_icu_value_internal(loc_name, LOC_VARIANT_TAG, &mut result, 0);
        if php_zend_type_core::value_is_positive(result) && php_zend_type_core::ptr_is_present(variant.is_null()) {
            let tokens = strtok_tokens(zstr_val(variant));
            for (idx, token) in tokens.iter().enumerate() {
                if php_zend_type_core::value_is_positive(idx) && libc_strlen(*token) <= 1 {
                    break;
                }
                add_next_index_stringl(return_value, *token, libc_strlen(*token));
            }
        }
        if php_zend_type_core::ptr_is_present(variant.is_null()) {
            zend_string_release_ex(variant, false);
        }
    }
    }
}

// strToMatch: lowercase + hyphens to underscores
fn str_to_match(str_: *const ::core::ffi::c_char, retstr: *mut ::core::ffi::c_char) -> i32 {
    unsafe {
    if php_zend_type_core::ptr_is_absent(str_.is_null()) || *str_ == 0 {
        return 0;
    }
    let mut i = 0;
    while *str_.add(i) != 0 {
        let c = *str_.add(i) as u8;
        *retstr.add(i) = if c == b'-' {
            b'_' as ::core::ffi::c_char
        } else {
            c.to_ascii_lowercase() as ::core::ffi::c_char
        };
        i += 1;
    }
    *retstr.add(i) = 0;
    1
    }
}

/// PHP_FUNCTION(locale_filter_matches)
pub fn zif_locale_filter_matches(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut lang_tag: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut lang_tag_len: usize = 0;
    let mut loc_range: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut loc_range_len: usize = 0;
    let mut bool_canonical = false;
    let mut result: i32 = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"pp|b\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut lang_tag,
        &raw mut lang_tag_len,
        &raw mut loc_range,
        &raw mut loc_range_len,
        &raw mut bool_canonical,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::value_is_zero(loc_range_len) {
        loc_range = intl_locale_get_default() as *mut ::core::ffi::c_char;
        loc_range_len = libc_strlen(loc_range);
    }
    if libc_strcmp(loc_range, b"*\0".as_ptr() as *const ::core::ffi::c_char) == 0 {
        retval_bool(&mut *(return_value), true);
        return;
    }
    if intl_check_locale_len(loc_range_len) {
        retval_null(&mut *(return_value));
        return;
    }
    if intl_check_locale_len(lang_tag_len) {
        retval_null(&mut *(return_value));
        return;
    }
    if bool_canonical {
        let can_loc_range =
            get_icu_value_internal(loc_range, LOC_CANONICALIZE_TAG, &mut result, 0);
        if php_zend_type_core::value_is_nonpositive(result) {
            intl_error_set(
                ::core::ptr::null_mut(),
                U_ZERO_ERROR,
                b"unable to canonicalize loc_range\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            retval_bool(&mut *(return_value), false);
            return;
        }
        let can_lang_tag =
            get_icu_value_internal(lang_tag, LOC_CANONICALIZE_TAG, &mut result, 0);
        if php_zend_type_core::value_is_nonpositive(result) {
            zend_string_release_ex(can_loc_range, false);
            intl_error_set(
                ::core::ptr::null_mut(),
                U_ZERO_ERROR,
                b"unable to canonicalize lang_tag\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            retval_bool(&mut *(return_value), false);
            return;
        }
        let cur_lang_tag =
            _ecalloc(1, zstr_len(can_lang_tag) + 1) as *mut ::core::ffi::c_char;
        result = str_to_match(zstr_val(can_lang_tag), cur_lang_tag);
        if php_zend_type_core::value_is_zero(result) {
            _efree(cur_lang_tag as *mut ::core::ffi::c_void);
            zend_string_release_ex(can_lang_tag, false);
            retval_bool(&mut *(return_value), false);
            return;
        }
        let cur_loc_range =
            _ecalloc(1, zstr_len(can_loc_range) + 1) as *mut ::core::ffi::c_char;
        result = str_to_match(zstr_val(can_loc_range), cur_loc_range);
        if php_zend_type_core::value_is_zero(result) {
            _efree(cur_lang_tag as *mut ::core::ffi::c_void);
            zend_string_release_ex(can_lang_tag, false);
            _efree(cur_loc_range as *mut ::core::ffi::c_void);
            zend_string_release_ex(can_loc_range, false);
            retval_bool(&mut *(return_value), false);
            return;
        }
        // check if prefix: strstr(cur_lang_tag, cur_loc_range) == cur_lang_tag
        let token = php_memnstr(
            cur_lang_tag,
            cur_loc_range,
            libc_strlen(cur_loc_range),
            cur_lang_tag.add(libc_strlen(cur_lang_tag)),
        );
        if php_zend_type_core::ptr_is_present(token.is_null()) && token == cur_lang_tag {
            let chrcheck = *token.add(libc_strlen(cur_loc_range)) as u8;
            if is_id_separator(chrcheck) || chrcheck == b'@' || php_zend_type_core::value_is_zero(chrcheck) {
                _efree(cur_lang_tag as *mut ::core::ffi::c_void);
                _efree(cur_loc_range as *mut ::core::ffi::c_void);
                zend_string_release_ex(can_lang_tag, false);
                zend_string_release_ex(can_loc_range, false);
                retval_bool(&mut *(return_value), true);
                return;
            }
        }
        _efree(cur_lang_tag as *mut ::core::ffi::c_void);
        _efree(cur_loc_range as *mut ::core::ffi::c_void);
        zend_string_release_ex(can_lang_tag, false);
        zend_string_release_ex(can_loc_range, false);
        retval_bool(&mut *(return_value), false);
    } else {
        let cur_lang_tag =
            _ecalloc(1, libc_strlen(lang_tag) + 1) as *mut ::core::ffi::c_char;
        result = str_to_match(lang_tag, cur_lang_tag);
        if php_zend_type_core::value_is_zero(result) {
            _efree(cur_lang_tag as *mut ::core::ffi::c_void);
            retval_bool(&mut *(return_value), false);
            return;
        }
        let cur_loc_range =
            _ecalloc(1, libc_strlen(loc_range) + 1) as *mut ::core::ffi::c_char;
        result = str_to_match(loc_range, cur_loc_range);
        if php_zend_type_core::value_is_zero(result) {
            _efree(cur_lang_tag as *mut ::core::ffi::c_void);
            _efree(cur_loc_range as *mut ::core::ffi::c_void);
            retval_bool(&mut *(return_value), false);
            return;
        }
        let token = php_memnstr(
            cur_lang_tag,
            cur_loc_range,
            libc_strlen(cur_loc_range),
            cur_lang_tag.add(libc_strlen(cur_lang_tag)),
        );
        if php_zend_type_core::ptr_is_present(token.is_null()) && token == cur_lang_tag {
            let chrcheck = *token.add(libc_strlen(cur_loc_range)) as u8;
            if is_id_separator(chrcheck) || php_zend_type_core::value_is_zero(chrcheck) {
                _efree(cur_lang_tag as *mut ::core::ffi::c_void);
                _efree(cur_loc_range as *mut ::core::ffi::c_void);
                retval_bool(&mut *(return_value), true);
                return;
            }
        }
        _efree(cur_lang_tag as *mut ::core::ffi::c_void);
        _efree(cur_loc_range as *mut ::core::ffi::c_void);
        retval_bool(&mut *(return_value), false);
    }
    }
}

// lookup_loc_range
fn lookup_loc_range(
    loc_range_in: *const ::core::ffi::c_char,
    hash_arr: *const zend_array,
    canonicalize: bool,
) -> *mut zend_string {
    unsafe {
    let mut cur_arr: Vec<(*mut ::core::ffi::c_char, *const ::core::ffi::c_char)> = Vec::new();
    let mut result: i32 = 0;
    let mut failed: Option<*mut zend_string> = None;
    hash_foreach_val(hash_arr, |ele_value| {
        if failed.is_some() {
            return;
        }
        let ele_value = zval_deref(ele_value);
        if (*ele_value).u1 & 0xff != IS_STRING {
            zend_argument_type_error(
                2,
                b"must only contain string values\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            failed = Some(::core::ptr::null_mut());
            return;
        }
        let s = (*ele_value).value.str_0;
        // zend_str_has_nul_byte
        let bytes = ::core::slice::from_raw_parts(zstr_val(s) as *const u8, zstr_len(s));
        if bytes.contains(&0) {
            zend_argument_value_error(
                2,
                b"must not contain any null bytes\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            failed = Some(::core::ptr::null_mut());
            return;
        }
        let dup = _estrndup(zstr_val(s), zstr_len(s));
        result = str_to_match(zstr_val(s), dup);
        if php_zend_type_core::value_is_zero(result) {
            intl_error_set(
                ::core::ptr::null_mut(),
                U_ILLEGAL_ARGUMENT_ERROR,
                b"unable to canonicalize lang_tag\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            _efree(dup as *mut ::core::ffi::c_void);
            failed = Some(::core::ptr::null_mut());
            return;
        }
        cur_arr.push((dup, zstr_val(s)));
    });
    let cleanup = |cur_arr: &Vec<(*mut ::core::ffi::c_char, *const ::core::ffi::c_char)>| {
        for (dup, _) in cur_arr {
            _efree(*dup as *mut ::core::ffi::c_void);
        }
    };
    if let Some(v) = failed {
        cleanup(&cur_arr);
        return v;
    }
    if canonicalize {
        for entry in cur_arr.iter_mut() {
            let lang_tag =
                get_icu_value_internal(entry.0, LOC_CANONICALIZE_TAG, &mut result, 0);
            if php_zend_type_core::value_is_not_one(result) || php_zend_type_core::ptr_is_absent(lang_tag.is_null()) || *zstr_val(lang_tag) == 0 {
                if php_zend_type_core::ptr_is_present(lang_tag.is_null()) {
                    zend_string_release_ex(lang_tag, false);
                }
                intl_error_set(
                    ::core::ptr::null_mut(),
                    U_ILLEGAL_ARGUMENT_ERROR,
                    b"unable to canonicalize lang_tag\0".as_ptr()
                        as *const ::core::ffi::c_char,
                );
                cleanup(&cur_arr);
                return ::core::ptr::null_mut();
            }
            entry.0 = _erealloc(
                entry.0 as *mut ::core::ffi::c_void,
                zstr_len(lang_tag) + 1,
            ) as *mut ::core::ffi::c_char;
            result = str_to_match(zstr_val(lang_tag), entry.0);
            zend_string_release_ex(lang_tag, false);
            if php_zend_type_core::value_is_zero(result) {
                intl_error_set(
                    ::core::ptr::null_mut(),
                    U_ILLEGAL_ARGUMENT_ERROR,
                    b"unable to canonicalize lang_tag\0".as_ptr()
                        as *const ::core::ffi::c_char,
                );
                cleanup(&cur_arr);
                return ::core::ptr::null_mut();
            }
        }
    }
    let mut loc_range = loc_range_in;
    let mut can_loc_range: *mut zend_string = ::core::ptr::null_mut();
    if canonicalize {
        can_loc_range =
            get_icu_value_internal(loc_range, LOC_CANONICALIZE_TAG, &mut result, 0);
        if php_zend_type_core::value_is_not_one(result) || php_zend_type_core::ptr_is_absent(can_loc_range.is_null()) || *zstr_val(can_loc_range) == 0 {
            intl_error_set(
                ::core::ptr::null_mut(),
                U_ILLEGAL_ARGUMENT_ERROR,
                b"unable to canonicalize loc_range\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(can_loc_range.is_null()) {
                zend_string_release_ex(can_loc_range, false);
            }
            cleanup(&cur_arr);
            return ::core::ptr::null_mut();
        } else {
            loc_range = zstr_val(can_loc_range);
        }
    }
    let cur_loc_range =
        _ecalloc(1, libc_strlen(loc_range) + 1) as *mut ::core::ffi::c_char;
    result = str_to_match(loc_range, cur_loc_range);
    if php_zend_type_core::ptr_is_present(can_loc_range.is_null()) {
        zend_string_release_ex(can_loc_range, false);
    }
    if php_zend_type_core::value_is_zero(result) {
        _efree(cur_loc_range as *mut ::core::ffi::c_void);
        intl_error_set(
            ::core::ptr::null_mut(),
            U_ILLEGAL_ARGUMENT_ERROR,
            b"unable to canonicalize lang_tag\0".as_ptr() as *const ::core::ffi::c_char,
        );
        cleanup(&cur_arr);
        return ::core::ptr::null_mut();
    }
    let mut saved_pos = libc_strlen(cur_loc_range) as i64;
    while php_zend_type_core::value_is_positive(saved_pos) {
        for entry in &cur_arr {
            if libc_strlen(entry.0) == saved_pos as usize
                && libc_strncmp(cur_loc_range, entry.0, saved_pos as usize) == 0
            {
                let str_ = if canonicalize { entry.0 } else { entry.1 };
                let return_value = zend_string_init(str_, libc_strlen(str_), false);
                _efree(cur_loc_range as *mut ::core::ffi::c_void);
                cleanup(&cur_arr);
                return return_value;
            }
        }
        saved_pos = get_strrtoken_pos(cur_loc_range, saved_pos);
    }
    _efree(cur_loc_range as *mut ::core::ffi::c_void);
    cleanup(&cur_arr);
    ::core::ptr::null_mut()
    }
}

/// PHP_FUNCTION(locale_lookup)
pub fn zif_locale_lookup(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut fallback_loc_str: *mut zend_string = ::core::ptr::null_mut();
    let mut loc_range: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut loc_range_len: usize = 0;
    let mut arr: *mut zval = ::core::ptr::null_mut();
    let mut bool_canonical = false;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"ap|bP!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut arr,
        &raw mut loc_range,
        &raw mut loc_range_len,
        &raw mut bool_canonical,
        &raw mut fallback_loc_str,
    ) == FAILURE
    {
        return;
    }
    // "P!" sets fallback_loc_str=NULL when null was passed
    if php_zend_type_core::value_is_zero(loc_range_len) {
        if php_zend_type_core::ptr_is_present(fallback_loc_str.is_null()) {
            loc_range = zstr_val(fallback_loc_str);
            loc_range_len = zstr_len(fallback_loc_str);
        } else {
            loc_range = intl_locale_get_default() as *mut ::core::ffi::c_char;
            loc_range_len = libc_strlen(loc_range);
        }
    }
    let hash_arr = (*arr).value.arr;
    if intl_check_locale_len(loc_range_len) {
        retval_null(&mut *(return_value));
        return;
    }
    if php_zend_type_core::ptr_is_absent(hash_arr.is_null()) || zend_hash_num_elements(&*(hash_arr)) == 0 {
        if php_zend_type_core::ptr_is_present(fallback_loc_str.is_null()) {
            retval_str(return_value, zend_string_copy(fallback_loc_str));
            return;
        }
        retval_empty_string(return_value);
        return;
    }
    let mut result_str = lookup_loc_range(loc_range, hash_arr, bool_canonical);
    if !eg_exception().is_null() {
        return;
    }
    if intl_error_get_code(::core::ptr::null_mut()) > U_ZERO_ERROR {
        if php_zend_type_core::ptr_is_present(result_str.is_null()) {
            zend_string_release_ex(result_str, false);
        }
        retval_null(&mut *(return_value));
        return;
    }
    if php_zend_type_core::ptr_is_absent(result_str.is_null()) || *zstr_val(result_str) == 0 {
        if php_zend_type_core::ptr_is_present(fallback_loc_str.is_null()) {
            result_str = zend_string_copy(fallback_loc_str);
        } else {
            retval_empty_string(return_value);
            return;
        }
    }
    retval_str(return_value, result_str);
    }
}

/// PHP_FUNCTION(locale_accept_from_http)
pub fn zif_locale_accept_from_http(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut http_accept: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut http_accept_len: usize = 0;
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut result_locale = [0 as ::core::ffi::c_char; 157];
    let mut out_result: i32 = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"s\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut http_accept,
        &raw mut http_accept_len,
    ) == FAILURE
    {
        return;
    }
    if http_accept_len > ULOC_FULLNAME_CAPACITY {
        let mut start = http_accept;
        loop {
            // strchr(start, ',')
            let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
            let mut i = 0;
            while *start.add(i) != 0 {
                if *start.add(i) as u8 == b',' {
                    end = start.add(i);
                    break;
                }
                i += 1;
            }
            let len = if php_zend_type_core::ptr_is_present(end.is_null()) {
                end.offset_from(start) as usize
            } else {
                http_accept_len - start.offset_from(http_accept) as usize
            };
            if len > ULOC_FULLNAME_CAPACITY {
                intl_error_set(
                    ::core::ptr::null_mut(),
                    U_ILLEGAL_ARGUMENT_ERROR,
                    b"locale string too long\0".as_ptr() as *const ::core::ffi::c_char,
                );
                retval_bool(&mut *(return_value), false);
                return;
            }
            if php_zend_type_core::ptr_is_absent(end.is_null()) {
                break;
            }
            start = end.add(1);
        }
    }
    let available = ures_openAvailableLocales(::core::ptr::null(), &raw mut status);
    // INTL_CHECK_STATUS
    intl_error_set_code(::core::ptr::null_mut(), status);
    if status > U_ZERO_ERROR {
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"failed to retrieve locale list\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    let len = uloc_acceptLanguageFromHTTP(
        result_locale.as_mut_ptr(),
        156,
        &raw mut out_result,
        http_accept,
        available,
        &raw mut status,
    );
    uenum_close(available);
    intl_error_set_code(::core::ptr::null_mut(), status);
    if status > U_ZERO_ERROR {
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"failed to find acceptable locale\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    // ULOC_ACCEPT_FAILED = 0
    if php_zend_type_core::value_is_negative(len) || php_zend_type_core::value_is_zero(out_result) {
        retval_bool(&mut *(return_value), false);
        return;
    }
    retval_stringl(return_value, result_locale.as_ptr(), len as usize);
    }
}

/// PHP_FUNCTION(locale_is_right_to_left)
pub fn zif_locale_is_right_to_left(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut locale: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut locale_len: usize = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"p\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut locale,
        &raw mut locale_len,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::value_is_zero(locale_len) {
        locale = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    retval_bool(&mut *(return_value), uloc_isRightToLeft(locale) != 0);
    }
}

/// PHP_FUNCTION(locale_add_likely_subtags)
pub fn zif_locale_add_likely_subtags(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut locale: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut locale_len: usize = 0;
    let mut maximized_locale = [0 as ::core::ffi::c_char; 157];
    let mut status: UErrorCode = U_ZERO_ERROR;
    if zend_parse_parameters(
        num_args(execute_data),
        b"p\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut locale,
        &raw mut locale_len,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::value_is_zero(locale_len) {
        locale = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    let maximized_locale_len = uloc_addLikelySubtags(
        locale,
        maximized_locale.as_mut_ptr(),
        maximized_locale.len() as i32,
        &raw mut status,
    );
    intl_error_set_code(::core::ptr::null_mut(), status);
    if status > U_ZERO_ERROR {
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"invalid locale\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    if php_zend_type_core::value_is_negative(maximized_locale_len) {
        retval_bool(&mut *(return_value), false);
        return;
    }
    retval_stringl(
        return_value,
        maximized_locale.as_ptr(),
        maximized_locale_len as usize,
    );
    }
}

/// PHP_FUNCTION(locale_minimize_subtags)
pub fn zif_locale_minimize_subtags(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut locale: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut locale_len: usize = 0;
    let mut minimized_locale = [0 as ::core::ffi::c_char; 157];
    let mut status: UErrorCode = U_ZERO_ERROR;
    if zend_parse_parameters(
        num_args(execute_data),
        b"p\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut locale,
        &raw mut locale_len,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::value_is_zero(locale_len) {
        locale = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    let minimized_locale_len = uloc_minimizeSubtags(
        locale,
        minimized_locale.as_mut_ptr(),
        minimized_locale.len() as i32,
        &raw mut status,
    );
    intl_error_set_code(::core::ptr::null_mut(), status);
    if status > U_ZERO_ERROR {
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"invalid locale\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    if php_zend_type_core::value_is_negative(minimized_locale_len) {
        retval_bool(&mut *(return_value), false);
        return;
    }
    retval_stringl(
        return_value,
        minimized_locale.as_ptr(),
        minimized_locale_len as usize,
    );
    }
}
