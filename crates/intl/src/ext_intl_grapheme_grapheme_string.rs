// Round 519 stage 2: hand translation of
// ext/intl/grapheme/grapheme_string.c (11 grapheme_* functions;
// ICU 74 C API ubrk_*/utext_*/ucol_*_74, never compiling
// ext/intl C/C++ as-is). Structure and error paths mirror
// upstream.

use crate::ext_intl_stage2_common::*;

pub type UBreakIterator = php_zend_layout::Ubreakiterator;
pub type UCollator = php_zend_layout::Ucollator;
#[repr(C)]
pub struct UText {
    _private: [u8; 0],
}

const UBRK_DONE: i32 = -1;
const UCOL_EQUAL: i32 = 0;

extern "C" {
    // ext_intl_grapheme_grapheme_util.rs
    fn grapheme_ascii_check(day: *const u8, len: usize) -> i64;
    fn grapheme_substr_ascii(
        str_: *mut ::core::ffi::c_char,
        str_len: usize,
        f: i32,
        l: i32,
        sub_str: *mut *mut ::core::ffi::c_char,
        sub_str_len: *mut i32,
    );
    fn grapheme_strrpos_ascii(
        haystack: *mut ::core::ffi::c_char,
        haystack_len: usize,
        needle: *mut ::core::ffi::c_char,
        needle_len: usize,
        offset: i32,
    ) -> i64;
    fn grapheme_strpos_utf16(
        haystack: *mut ::core::ffi::c_char,
        haystack_len: usize,
        needle: *mut ::core::ffi::c_char,
        needle_len: usize,
        offset: i32,
        puchar_pos: *mut i32,
        f_ignore_case: i32,
        last: i32,
        locale: *const ::core::ffi::c_char,
    ) -> i32;
    fn grapheme_split_string(
        text: *const u16,
        text_length: i32,
        boundary_array: *mut i32,
        boundary_array_len: i32,
    ) -> i32;
    fn grapheme_get_break_iterator(
        stack_buffer: *mut ::core::ffi::c_void,
        status: *mut UErrorCode,
    ) -> *mut UBreakIterator;
    // ICU C API
    #[link_name = "ubrk_close_74"]
    fn ubrk_close(bi: *mut UBreakIterator);
    #[link_name = "ubrk_setText_74"]
    fn ubrk_setText(
        bi: *mut UBreakIterator,
        text: *const u16,
        text_length: i32,
        status: *mut UErrorCode,
    );
    #[link_name = "ubrk_setUText_74"]
    fn ubrk_setUText(
        bi: *mut UBreakIterator,
        text: *mut UText,
        status: *mut UErrorCode,
    );
    #[link_name = "ubrk_next_74"]
    fn ubrk_next(bi: *mut UBreakIterator) -> i32;
    #[link_name = "ubrk_previous_74"]
    fn ubrk_previous(bi: *mut UBreakIterator) -> i32;
    #[link_name = "ubrk_first_74"]
    fn ubrk_first(bi: *mut UBreakIterator) -> i32;
    #[link_name = "ubrk_last_74"]
    fn ubrk_last(bi: *mut UBreakIterator) -> i32;
    #[link_name = "ubrk_current_74"]
    fn ubrk_current(bi: *mut UBreakIterator) -> i32;
    #[link_name = "utext_openUTF8_74"]
    fn utext_openUTF8(
        ut: *mut UText,
        s: *const ::core::ffi::c_char,
        length: i64,
        status: *mut UErrorCode,
    ) -> *mut UText;
    #[link_name = "utext_close_74"]
    fn utext_close(ut: *mut UText) -> *mut UText;
    #[link_name = "ucol_open_74"]
    fn ucol_open(
        loc: *const ::core::ffi::c_char,
        status: *mut UErrorCode,
    ) -> *mut UCollator;
    #[link_name = "ucol_close_74"]
    fn ucol_close(coll: *mut UCollator);
    #[link_name = "ucol_strcoll_74"]
    fn ucol_strcoll(
        coll: *const UCollator,
        source: *const u16,
        source_length: i32,
        target: *const u16,
        target_length: i32,
    ) -> i32;
}

// OUTSIDE_STRING(offset, max_len)
fn outside_string(offset: i64, max_len: usize) -> bool {
    offset <= i32::MIN as i64
        || offset > i32::MAX as i64
        || if php_zend_type_core::value_is_negative(offset) {
            -offset > max_len as i64
        } else {
            offset > max_len as i64
        }
}

/// PHP_FUNCTION(grapheme_strlen)
#[no_mangle]
pub unsafe extern "C" fn zif_grapheme_strlen(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    let mut string: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut string_len: usize = 0;
    let mut ustring: *mut u16 = ::core::ptr::null_mut();
    let mut ustring_len: i32 = 0;
    let mut status: UErrorCode = U_ZERO_ERROR;

    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"s\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut string,
        &raw mut string_len,
    ) == FAILURE
    {
        return;
    }
    let mut ret_len = grapheme_ascii_check(string as *const u8, string_len);
    if php_zend_type_core::value_is_nonnegative(ret_len) {
        retval_long(&mut *(return_value), string_len as i64);
        return;
    }
    intl_convert_utf8_to_utf16(
        &raw mut ustring,
        &raw mut ustring_len,
        string,
        string_len,
        &raw mut status,
    );
    if status > U_ZERO_ERROR {
        intl_error_set_code(::core::ptr::null_mut(), status);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Error converting input string to UTF-16\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(ustring.is_null()) {
            _efree(ustring as *mut ::core::ffi::c_void);
        }
        retval_null(&mut *(return_value));
        return;
    }
    ret_len = grapheme_split_string(ustring, ustring_len, ::core::ptr::null_mut(), 0) as i64;
    if php_zend_type_core::ptr_is_present(ustring.is_null()) {
        _efree(ustring as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::value_is_nonnegative(ret_len) {
        retval_long(&mut *(return_value), ret_len);
    } else {
        retval_bool(&mut *(return_value), false);
    }
}

// Shared strpos-family parse: (haystack, needle, offset=0, locale="")
unsafe fn parse_strpos(
    execute_data: *mut zend_execute_data,
    haystack: &mut *mut ::core::ffi::c_char,
    haystack_len: &mut usize,
    needle: &mut *mut ::core::ffi::c_char,
    needle_len: &mut usize,
    loffset: &mut i64,
    locale: &mut *mut ::core::ffi::c_char,
    locale_len: &mut usize,
) -> bool {
    zend_parse_parameters(
        num_args(execute_data),
        b"ss|lp\0".as_ptr() as *const ::core::ffi::c_char,
        haystack,
        haystack_len,
        needle,
        needle_len,
        loffset,
        locale,
        locale_len,
    ) != FAILURE
}

/// PHP_FUNCTION(grapheme_strpos)
#[no_mangle]
pub unsafe extern "C" fn zif_grapheme_strpos(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    let (mut haystack, mut needle, mut locale) = (
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        b"\0".as_ptr() as *mut ::core::ffi::c_char,
    );
    let (mut haystack_len, mut needle_len, mut locale_len) = (0usize, 0usize, 0usize);
    let mut loffset: i64 = 0;
    intl_error_reset(::core::ptr::null_mut());
    if !parse_strpos(
        execute_data,
        &mut haystack,
        &mut haystack_len,
        &mut needle,
        &mut needle_len,
        &mut loffset,
        &mut locale,
        &mut locale_len,
    ) {
        return;
    }
    if outside_string(loffset, haystack_len) {
        zend_argument_value_error(
            3,
            b"must be contained in argument #1 ($haystack)\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let offset = loffset as i32;
    let noffset = if php_zend_type_core::value_is_nonnegative(offset) {
        offset as usize
    } else {
        (haystack_len as i32 + offset) as usize
    };
    if php_zend_type_core::value_is_nonnegative(offset)
        && php_zend_type_core::value_is_zero(locale_len)
        && grapheme_ascii_check(haystack as *const u8, haystack_len) >= 0
    {
        let found = php_memnstr(
            haystack.add(noffset),
            needle,
            needle_len,
            haystack.add(haystack_len),
        );
        if php_zend_type_core::ptr_is_present(found.is_null()) {
            retval_long(&mut *(return_value), found.offset_from(haystack) as i64);
            return;
        }
        if grapheme_ascii_check(needle as *const u8, needle_len) >= 0 {
            retval_bool(&mut *(return_value), false);
            return;
        }
    }
    let ret_pos = grapheme_strpos_utf16(
        haystack,
        haystack_len,
        needle,
        needle_len,
        offset,
        ::core::ptr::null_mut(),
        0,
        0,
        locale,
    );
    if php_zend_type_core::value_is_nonnegative(ret_pos) {
        retval_long(&mut *(return_value), ret_pos as i64);
    } else {
        retval_bool(&mut *(return_value), false);
    }
}

/// PHP_FUNCTION(grapheme_stripos)
#[no_mangle]
pub unsafe extern "C" fn zif_grapheme_stripos(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    let (mut haystack, mut needle, mut locale) = (
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        b"\0".as_ptr() as *mut ::core::ffi::c_char,
    );
    let (mut haystack_len, mut needle_len, mut locale_len) = (0usize, 0usize, 0usize);
    let mut loffset: i64 = 0;
    intl_error_reset(::core::ptr::null_mut());
    if !parse_strpos(
        execute_data,
        &mut haystack,
        &mut haystack_len,
        &mut needle,
        &mut needle_len,
        &mut loffset,
        &mut locale,
        &mut locale_len,
    ) {
        return;
    }
    if outside_string(loffset, haystack_len) {
        zend_argument_value_error(
            3,
            b"must be contained in argument #1 ($haystack)\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let offset = loffset as i32;
    let is_ascii =
        php_zend_type_core::value_is_zero(locale_len) && grapheme_ascii_check(haystack as *const u8, haystack_len) >= 0;
    if is_ascii {
        let noffset = if php_zend_type_core::value_is_nonnegative(offset) {
            offset
        } else {
            haystack_len as i32 + offset
        };
        let needle_dup = _estrndup(needle, needle_len);
        zend_str_tolower(needle_dup, needle_len);
        let haystack_dup = _estrndup(haystack, haystack_len);
        zend_str_tolower(haystack_dup, haystack_len);
        let found = php_memnstr(
            haystack_dup.add(noffset as usize),
            needle_dup,
            needle_len,
            haystack_dup.add(haystack_len),
        );
        let found_off = if php_zend_type_core::ptr_is_absent(found.is_null()) {
            -1
        } else {
            found.offset_from(haystack_dup) as i64
        };
        _efree(haystack_dup as *mut ::core::ffi::c_void);
        _efree(needle_dup as *mut ::core::ffi::c_void);
        if php_zend_type_core::value_is_nonnegative(found_off) {
            retval_long(&mut *(return_value), found_off);
            return;
        }
        if grapheme_ascii_check(needle as *const u8, needle_len) >= 0 {
            retval_bool(&mut *(return_value), false);
            return;
        }
    }
    let ret_pos = grapheme_strpos_utf16(
        haystack,
        haystack_len,
        needle,
        needle_len,
        offset,
        ::core::ptr::null_mut(),
        1,
        0,
        locale,
    );
    if php_zend_type_core::value_is_nonnegative(ret_pos) {
        retval_long(&mut *(return_value), ret_pos as i64);
    } else {
        retval_bool(&mut *(return_value), false);
    }
}

/// PHP_FUNCTION(grapheme_strrpos)
#[no_mangle]
pub unsafe extern "C" fn zif_grapheme_strrpos(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    let (mut haystack, mut needle, mut locale) = (
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        b"\0".as_ptr() as *mut ::core::ffi::c_char,
    );
    let (mut haystack_len, mut needle_len, mut locale_len) = (0usize, 0usize, 0usize);
    let mut loffset: i64 = 0;
    intl_error_reset(::core::ptr::null_mut());
    if !parse_strpos(
        execute_data,
        &mut haystack,
        &mut haystack_len,
        &mut needle,
        &mut needle_len,
        &mut loffset,
        &mut locale,
        &mut locale_len,
    ) {
        return;
    }
    if outside_string(loffset, haystack_len) {
        zend_argument_value_error(
            3,
            b"must be contained in argument #1 ($haystack)\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let offset = loffset as i32;
    let is_ascii =
        php_zend_type_core::value_is_zero(locale_len) && grapheme_ascii_check(haystack as *const u8, haystack_len) >= 0;
    if is_ascii {
        let ret_pos =
            grapheme_strrpos_ascii(haystack, haystack_len, needle, needle_len, offset);
        if php_zend_type_core::value_is_nonnegative(ret_pos) {
            retval_long(&mut *(return_value), ret_pos);
            return;
        }
        if grapheme_ascii_check(needle as *const u8, needle_len) >= 0 {
            retval_bool(&mut *(return_value), false);
            return;
        }
    }
    let ret_pos = grapheme_strpos_utf16(
        haystack,
        haystack_len,
        needle,
        needle_len,
        offset,
        ::core::ptr::null_mut(),
        0,
        1,
        locale,
    );
    if php_zend_type_core::value_is_nonnegative(ret_pos) {
        retval_long(&mut *(return_value), ret_pos as i64);
    } else {
        retval_bool(&mut *(return_value), false);
    }
}

/// PHP_FUNCTION(grapheme_strripos)
#[no_mangle]
pub unsafe extern "C" fn zif_grapheme_strripos(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    let (mut haystack, mut needle, mut locale) = (
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        b"\0".as_ptr() as *mut ::core::ffi::c_char,
    );
    let (mut haystack_len, mut needle_len, mut locale_len) = (0usize, 0usize, 0usize);
    let mut loffset: i64 = 0;
    intl_error_reset(::core::ptr::null_mut());
    if !parse_strpos(
        execute_data,
        &mut haystack,
        &mut haystack_len,
        &mut needle,
        &mut needle_len,
        &mut loffset,
        &mut locale,
        &mut locale_len,
    ) {
        return;
    }
    if outside_string(loffset, haystack_len) {
        zend_argument_value_error(
            3,
            b"must be contained in argument #1 ($haystack)\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let offset = loffset as i32;
    let is_ascii =
        php_zend_type_core::value_is_zero(locale_len) && grapheme_ascii_check(haystack as *const u8, haystack_len) >= 0;
    if is_ascii {
        let needle_dup = _estrndup(needle, needle_len);
        zend_str_tolower(needle_dup, needle_len);
        let haystack_dup = _estrndup(haystack, haystack_len);
        zend_str_tolower(haystack_dup, haystack_len);
        let ret_pos =
            grapheme_strrpos_ascii(haystack_dup, haystack_len, needle_dup, needle_len, offset);
        _efree(haystack_dup as *mut ::core::ffi::c_void);
        _efree(needle_dup as *mut ::core::ffi::c_void);
        if php_zend_type_core::value_is_nonnegative(ret_pos) {
            retval_long(&mut *(return_value), ret_pos);
            return;
        }
        if grapheme_ascii_check(needle as *const u8, needle_len) >= 0 {
            retval_bool(&mut *(return_value), false);
            return;
        }
    }
    let ret_pos = grapheme_strpos_utf16(
        haystack,
        haystack_len,
        needle,
        needle_len,
        offset,
        ::core::ptr::null_mut(),
        1,
        1,
        locale,
    );
    if php_zend_type_core::value_is_nonnegative(ret_pos) {
        retval_long(&mut *(return_value), ret_pos as i64);
    } else {
        retval_bool(&mut *(return_value), false);
    }
}

/// PHP_FUNCTION(grapheme_substr)
#[no_mangle]
pub unsafe extern "C" fn zif_grapheme_substr(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    let (mut str_, mut locale) = (
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        b"\0".as_ptr() as *mut ::core::ffi::c_char,
    );
    let (mut str_len, mut locale_len) = (0usize, 0usize);
    let mut lstart: i64 = 0;
    let mut length: i64 = 0;
    let mut no_length = true;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"sl|l!p\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut str_,
        &raw mut str_len,
        &raw mut lstart,
        &raw mut length,
        &raw mut no_length,
        &raw mut locale,
        &raw mut locale_len,
    ) == FAILURE
    {
        return;
    }
    if !crate::intl_core::int32_arg_valid(lstart) {
        zend_argument_value_error(
            2,
            b"is too large\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut start = lstart as i32;
    if no_length {
        length = str_len as i64;
    }
    if !crate::intl_core::int32_arg_valid(length) {
        zend_argument_value_error(
            3,
            b"is too large\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    if grapheme_ascii_check(str_ as *const u8, str_len) >= 0 {
        let mut asub_str_len: i32 = 0;
        let mut sub_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        grapheme_substr_ascii(
            str_,
            str_len,
            start,
            length as i32,
            &raw mut sub_str,
            &raw mut asub_str_len,
        );
        if php_zend_type_core::ptr_is_absent(sub_str.is_null()) {
            intl_error_set(
                ::core::ptr::null_mut(),
                U_ILLEGAL_ARGUMENT_ERROR,
                b"invalid parameters\0".as_ptr() as *const ::core::ffi::c_char,
            );
            retval_bool(&mut *(return_value), false);
            return;
        }
        retval_stringl(return_value, sub_str, asub_str_len as usize);
        return;
    }
    let mut ustr: *mut u16 = ::core::ptr::null_mut();
    let mut ustr_len: i32 = 0;
    let mut status: UErrorCode = U_ZERO_ERROR;
    intl_convert_utf8_to_utf16(&raw mut ustr, &raw mut ustr_len, str_, str_len, &raw mut status);
    if status > U_ZERO_ERROR {
        intl_error_set_code(::core::ptr::null_mut(), status);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Error converting input string to UTF-16\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(ustr.is_null()) {
            _efree(ustr as *mut ::core::ffi::c_void);
        }
        retval_bool(&mut *(return_value), false);
        return;
    }
    let bi = grapheme_get_break_iterator(::core::ptr::null_mut(), &raw mut status);
    if status > U_ZERO_ERROR {
        retval_bool(&mut *(return_value), false);
        return;
    }
    ubrk_setText(bi, ustr, ustr_len, &raw mut status);
    let (iter_val, previous) = if php_zend_type_core::value_is_negative(start) {
        ubrk_last(bi);
        (1, true)
    } else {
        (-1, false)
    };
    let mut sub_str_start_pos = 0;
    while php_zend_type_core::value_is_nonzero(start) {
        sub_str_start_pos = if previous {
            ubrk_previous(bi)
        } else {
            ubrk_next(bi)
        };
        if UBRK_DONE == sub_str_start_pos {
            break;
        }
        start += iter_val;
    }
    if php_zend_type_core::value_is_nonzero(start) {
        if php_zend_type_core::value_is_positive(start) {
            if php_zend_type_core::ptr_is_present(ustr.is_null()) {
                _efree(ustr as *mut ::core::ffi::c_void);
            }
            ubrk_close(bi);
            retval_empty_string(return_value);
            return;
        }
        sub_str_start_pos = 0;
        ubrk_first(bi);
    }
    if length >= str_len as i32 as i64 {
        status = U_ZERO_ERROR;
        let u8_sub_str = intl_convert_utf16_to_utf8(
            ustr.add(sub_str_start_pos as usize),
            ustr_len - sub_str_start_pos,
            &raw mut status,
        );
        if php_zend_type_core::ptr_is_present(ustr.is_null()) {
            _efree(ustr as *mut ::core::ffi::c_void);
        }
        ubrk_close(bi);
        if php_zend_type_core::ptr_is_absent(u8_sub_str.is_null()) {
            intl_error_set_code(::core::ptr::null_mut(), status);
            intl_error_set_custom_msg(
                ::core::ptr::null_mut(),
                b"Error converting output string to UTF-8\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            retval_bool(&mut *(return_value), false);
            return;
        }
        retval_str(return_value, u8_sub_str);
        return;
    }
    if php_zend_type_core::value_is_zero(length) {
        if php_zend_type_core::ptr_is_present(ustr.is_null()) {
            _efree(ustr as *mut ::core::ffi::c_void);
        }
        ubrk_close(bi);
        retval_empty_string(return_value);
        return;
    }
    let (iter_val, previous) = if php_zend_type_core::value_is_negative(length) {
        ubrk_last(bi);
        (1, true)
    } else {
        (-1, false)
    };
    let mut sub_str_end_pos = 0;
    while php_zend_type_core::value_is_nonzero(length) {
        sub_str_end_pos = if previous {
            ubrk_previous(bi)
        } else {
            ubrk_next(bi)
        };
        if UBRK_DONE == sub_str_end_pos {
            break;
        }
        length += iter_val;
    }
    ubrk_close(bi);
    if UBRK_DONE == sub_str_end_pos {
        if php_zend_type_core::value_is_negative(length) {
            _efree(ustr as *mut ::core::ffi::c_void);
            retval_empty_string(return_value);
            return;
        } else {
            sub_str_end_pos = ustr_len;
        }
    }
    if sub_str_start_pos > sub_str_end_pos {
        _efree(ustr as *mut ::core::ffi::c_void);
        retval_empty_string(return_value);
        return;
    }
    status = U_ZERO_ERROR;
    let u8_sub_str = intl_convert_utf16_to_utf8(
        ustr.add(sub_str_start_pos as usize),
        sub_str_end_pos - sub_str_start_pos,
        &raw mut status,
    );
    _efree(ustr as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_absent(u8_sub_str.is_null()) {
        intl_error_set_code(::core::ptr::null_mut(), status);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Error converting output string to UTF-8\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    retval_str(return_value, u8_sub_str);
}

/// strstr_common_handler
unsafe fn strstr_common_handler(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
    f_ignore_case: i32,
) {
    let (mut haystack, mut needle, mut locale) = (
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        b"\0".as_ptr() as *mut ::core::ffi::c_char,
    );
    let (mut haystack_len, mut needle_len, mut locale_len) = (0usize, 0usize, 0usize);
    let mut part = false;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"ss|bp\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut haystack,
        &raw mut haystack_len,
        &raw mut needle,
        &raw mut needle_len,
        &raw mut part,
        &raw mut locale,
        &raw mut locale_len,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::value_is_zero(f_ignore_case)
        && php_zend_type_core::value_is_zero(locale_len)
        && grapheme_ascii_check(haystack as *const u8, haystack_len) >= 0
        && grapheme_ascii_check(needle as *const u8, needle_len) >= 0
    {
        let found = php_memnstr(haystack, needle, needle_len, haystack.add(haystack_len));
        if php_zend_type_core::ptr_is_absent(found.is_null()) {
            retval_bool(&mut *(return_value), false);
            return;
        }
        let found_offset = found.offset_from(haystack) as usize;
        if part {
            retval_stringl(return_value, haystack, found_offset);
        } else {
            retval_stringl(return_value, found, haystack_len - found_offset);
        }
        return;
    }
    let mut uchar_pos: i32 = 0;
    let mut ret_pos = grapheme_strpos_utf16(
        haystack,
        haystack_len,
        needle,
        needle_len,
        0,
        &raw mut uchar_pos,
        f_ignore_case,
        0,
        locale,
    );
    if php_zend_type_core::value_is_negative(ret_pos) {
        retval_bool(&mut *(return_value), false);
        return;
    }
    // U8_FWD_N(haystack, ret_pos, haystack_len, uchar_pos)
    ret_pos = 0;
    let mut n = uchar_pos;
    while php_zend_type_core::value_is_positive(n) && (ret_pos as usize) < haystack_len {
        let b = *haystack.add(ret_pos as usize) as u8;
        ret_pos += if b < 0x80 {
            1
        } else if b < 0xe0 {
            2
        } else if b < 0xf0 {
            3
        } else {
            4
        };
        n -= 1;
    }
    if part {
        retval_stringl(return_value, haystack, ret_pos as usize);
    } else {
        retval_stringl(
            return_value,
            haystack.add(ret_pos as usize),
            haystack_len - ret_pos as usize,
        );
    }
}

/// PHP_FUNCTION(grapheme_strstr)
#[no_mangle]
pub unsafe extern "C" fn zif_grapheme_strstr(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    strstr_common_handler(execute_data, return_value, 0);
}

/// PHP_FUNCTION(grapheme_stristr)
#[no_mangle]
pub unsafe extern "C" fn zif_grapheme_stristr(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    strstr_common_handler(execute_data, return_value, 1);
}

// grapheme_extract iterators (operate on UTF-8 UText positions)
unsafe fn grapheme_extract_charcount_iter(
    bi: *mut UBreakIterator,
    mut csize: i32,
    pstr: *const u8,
    str_len: i32,
) -> i32 {
    let mut ret_pos = 0;
    let mut count = 0;
    loop {
        let pos = ubrk_next(bi);
        if UBRK_DONE == pos {
            break;
        }
        let mut break_pos = ret_pos;
        while break_pos < pos {
            count += 1;
            let prev_break_pos = break_pos;
            // U8_FWD_1
            if break_pos < str_len {
                let b = *pstr.add(break_pos as usize);
                break_pos += if b < 0x80 {
                    1
                } else if b < 0xe0 {
                    2
                } else if b < 0xf0 {
                    3
                } else {
                    4
                };
                if break_pos > str_len {
                    break_pos = str_len;
                }
            }
            if prev_break_pos == break_pos {
                csize = 0;
                break;
            }
        }
        if count > csize {
            break;
        }
        ret_pos = break_pos;
    }
    ret_pos
}
unsafe fn grapheme_extract_bytecount_iter(
    bi: *mut UBreakIterator,
    bsize: i32,
    _pstr: *const u8,
    _str_len: i32,
) -> i32 {
    let mut ret_pos = 0;
    loop {
        let pos = ubrk_next(bi);
        if UBRK_DONE == pos {
            break;
        }
        if pos > bsize {
            break;
        }
        ret_pos = pos;
    }
    ret_pos
}
unsafe fn grapheme_extract_count_iter(
    bi: *mut UBreakIterator,
    mut size: i32,
    _pstr: *const u8,
    _str_len: i32,
) -> i32 {
    let mut ret_pos = 0;
    while php_zend_type_core::value_is_nonzero(size) {
        let next_pos = ubrk_next(bi);
        if UBRK_DONE == next_pos {
            break;
        }
        ret_pos = next_pos;
        size -= 1;
    }
    ret_pos
}

/// PHP_FUNCTION(grapheme_extract)
#[no_mangle]
pub unsafe extern "C" fn zif_grapheme_extract(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    let mut str_: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut str_len: usize = 0;
    let mut size: i64 = 0;
    let mut lstart: i64 = 0;
    let mut extract_type: i64 = 0; // GRAPHEME_EXTRACT_TYPE_COUNT
    let mut next: *mut zval = ::core::ptr::null_mut();
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"sl|llz\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut str_,
        &raw mut str_len,
        &raw mut size,
        &raw mut extract_type,
        &raw mut lstart,
        &raw mut next,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::value_is_negative(lstart) {
        lstart += str_len as i64;
    }
    if php_zend_type_core::ptr_is_present(next.is_null()) {
        try_assign_ref_long(next, lstart);
        if !eg_exception().is_null() {
            return;
        }
    }
    if !crate::intl_core::grapheme_extract_type_valid(extract_type) {
        zend_argument_value_error(
            3,
            b"must be one of GRAPHEME_EXTR_COUNT, GRAPHEME_EXTR_MAXBYTES, or GRAPHEME_EXTR_MAXCHARS\0"
                .as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    if lstart > i32::MAX as i64 || php_zend_type_core::value_is_negative(lstart) || lstart as usize >= str_len {
        intl_error_set(
            ::core::ptr::null_mut(),
            U_ILLEGAL_ARGUMENT_ERROR,
            b"start not contained in string\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    if !crate::intl_core::grapheme_size_valid(size) {
        zend_argument_value_error(
            2,
            b"must be greater than or equal to 0\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if size > i32::MAX as i64 {
        zend_argument_value_error(
            2,
            b"is too large\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero(size) {
        retval_empty_string(return_value);
        return;
    }
    let mut start = lstart as i32;
    let mut pstr = str_.add(start as usize);
    // U8_IS_SINGLE / U8_IS_LEAD
    let is_single_or_lead = |b: u8| b < 0x80 || b >= 0xc0;
    if !is_single_or_lead(*pstr as u8) {
        let str_end = str_.add(str_len);
        while !is_single_or_lead(*pstr as u8) {
            pstr = pstr.add(1);
            start += 1;
            if pstr >= str_end {
                intl_error_set(
                    ::core::ptr::null_mut(),
                    U_ILLEGAL_ARGUMENT_ERROR,
                    b"grapheme_extract: invalid input string\0".as_ptr()
                        as *const ::core::ffi::c_char,
                );
                retval_bool(&mut *(return_value), false);
                return;
            }
        }
    }
    str_len -= pstr.offset_from(str_) as usize;
    if grapheme_ascii_check(
        pstr as *const u8,
        ::core::cmp::min(size as usize + 1, str_len),
    ) != -1
    {
        let nsize = ::core::cmp::min(size as usize, str_len);
        if php_zend_type_core::ptr_is_present(next.is_null()) {
            try_assign_ref_long(next, start as i64 + nsize as i64);
        }
        retval_stringl(return_value, pstr, nsize);
        return;
    }
    // UText on the stack: UTEXT_INITIALIZER is zeroed with
    // magic; utext_openUTF8(NULL,...) allocates instead, which
    // upstream grapheme_str_split also relies on.
    let mut status: UErrorCode = U_ZERO_ERROR;
    let ut = utext_openUTF8(
        ::core::ptr::null_mut(),
        pstr,
        str_len as i64,
        &raw mut status,
    );
    if status > U_ZERO_ERROR {
        intl_error_set_code(::core::ptr::null_mut(), status);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Error opening UTF-8 text\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    status = U_ZERO_ERROR;
    let bi = grapheme_get_break_iterator(::core::ptr::null_mut(), &raw mut status);
    ubrk_setUText(bi, ut, &raw mut status);
    let ret_pos = match extract_type {
        0 => grapheme_extract_count_iter(bi, size as i32, pstr as *const u8, str_len as i32),
        1 => grapheme_extract_bytecount_iter(bi, size as i32, pstr as *const u8, str_len as i32),
        _ => grapheme_extract_charcount_iter(bi, size as i32, pstr as *const u8, str_len as i32),
    };
    utext_close(ut);
    ubrk_close(bi);
    if php_zend_type_core::ptr_is_present(next.is_null()) {
        try_assign_ref_long(next, start as i64 + ret_pos as i64);
    }
    retval_stringl(return_value, pstr, ret_pos as usize);
}

/// PHP_FUNCTION(grapheme_str_split)
#[no_mangle]
pub unsafe extern "C" fn zif_grapheme_str_split(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    let mut str_: *mut zend_string = ::core::ptr::null_mut();
    let mut split_len: i64 = 1;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"S|l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut str_,
        &raw mut split_len,
    ) == FAILURE
    {
        return;
    }
    if !crate::intl_core::grapheme_split_cost_valid(split_len) {
        zend_argument_value_error(
            2,
            b"must be greater than 0 and less than or equal to %d\0".as_ptr()
                as *const ::core::ffi::c_char,
            (u32::MAX / 4) as i32,
        );
        return;
    }
    if zstr_len(str_) == 0 {
        retval_empty_array(return_value);
        return;
    }
    let mut pstr = zstr_val(str_);
    let mut ustatus: UErrorCode = U_ZERO_ERROR;
    let ut = utext_openUTF8(
        ::core::ptr::null_mut(),
        pstr,
        zstr_len(str_) as i64,
        &raw mut ustatus,
    );
    if ustatus > U_ZERO_ERROR {
        intl_error_set_code(::core::ptr::null_mut(), ustatus);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Error opening UTF-8 text\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    ustatus = U_ZERO_ERROR;
    let bi = grapheme_get_break_iterator(::core::ptr::null_mut(), &raw mut ustatus);
    if ustatus > U_ZERO_ERROR {
        retval_bool(&mut *(return_value), false);
        return;
    }
    ubrk_setUText(bi, ut, &raw mut ustatus);
    let mut pos: i32 = 0;
    array_init(return_value);
    let mut end = pstr;
    let mut i: i64 = 0;
    let mut current: i32 = 0;
    let mut end_len: i32 = 0;
    while pos != UBRK_DONE {
        end_len = pos - current;
        pos = ubrk_next(bi);
        if i == split_len - 1 {
            if pos != UBRK_DONE {
                add_next_index_stringl(return_value, pstr, (pos - current) as usize);
                if eg_has_oom() {
                    // goto oom: RETURN_OOM with the partial array
                    utext_close(ut);
                    ubrk_close(bi);
                    return;
                }
                end = pstr.add((pos - current) as usize);
                i = 0;
                pstr = pstr.add((pos - current) as usize);
                current = pos;
            }
        } else {
            i += 1;
        }
    }
    if php_zend_type_core::value_is_nonzero(i) && php_zend_type_core::value_is_nonzero(end_len) {
        add_next_index_stringl(return_value, end, end_len as usize);
    }
    utext_close(ut);
    ubrk_close(bi);
}

/// PHP_FUNCTION(grapheme_levenshtein)
#[no_mangle]
pub unsafe extern "C" fn zif_grapheme_levenshtein(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    let (mut string1, mut string2): (*mut zend_string, *mut zend_string) =
        (::core::ptr::null_mut(), ::core::ptr::null_mut());
    let (mut cost_ins, mut cost_rep, mut cost_del) = (1i64, 1i64, 1i64);
    let mut locale = b"\0".as_ptr() as *mut ::core::ffi::c_char;
    let mut locale_len: usize = 0;
    if zend_parse_parameters(
        num_args(execute_data),
        b"SS|lllp\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut string1,
        &raw mut string2,
        &raw mut cost_ins,
        &raw mut cost_rep,
        &raw mut cost_del,
        &raw mut locale,
        &raw mut locale_len,
    ) == FAILURE
    {
        return;
    }
    for (arg, cost) in [(3u32, cost_ins), (4, cost_rep), (5, cost_del)] {
        if !crate::intl_core::grapheme_split_cost_valid(cost) {
            zend_argument_value_error(
                arg,
                b"must be greater than 0 and less than or equal to %d\0".as_ptr()
                    as *const ::core::ffi::c_char,
                (u32::MAX / 4) as i32,
            );
            return;
        }
    }
    if zstr_len(string1) < zstr_len(string2) && cost_ins == cost_rep && cost_rep == cost_del {
        ::core::mem::swap(&mut string1, &mut string2);
    }
    let mut ustring1: *mut u16 = ::core::ptr::null_mut();
    let mut ustring2: *mut u16 = ::core::ptr::null_mut();
    let (mut ustring1_len, mut ustring2_len) = (0i32, 0i32);
    let mut ustatus: UErrorCode = U_ZERO_ERROR;
    intl_convert_utf8_to_utf16(
        &raw mut ustring1,
        &raw mut ustring1_len,
        zstr_val(string1),
        zstr_len(string1),
        &raw mut ustatus,
    );
    if eg_has_oom() {
        // goto out_ustring1: RETURN_OOM (return_value untouched)
        if php_zend_type_core::ptr_is_present(ustring1.is_null()) {
            _efree(ustring1 as *mut ::core::ffi::c_void);
        }
        return;
    }
    if ustatus > U_ZERO_ERROR {
        intl_error_set_code(::core::ptr::null_mut(), ustatus);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Error converting input string to UTF-16\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        if php_zend_type_core::ptr_is_present(ustring1.is_null()) {
            _efree(ustring1 as *mut ::core::ffi::c_void);
        }
        return;
    }
    intl_convert_utf8_to_utf16(
        &raw mut ustring2,
        &raw mut ustring2_len,
        zstr_val(string2),
        zstr_len(string2),
        &raw mut ustatus,
    );
    if eg_has_oom() {
        // goto out_ustring2: RETURN_OOM (return_value untouched)
        if php_zend_type_core::ptr_is_present(ustring2.is_null()) {
            _efree(ustring2 as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::ptr_is_present(ustring1.is_null()) {
            _efree(ustring1 as *mut ::core::ffi::c_void);
        }
        return;
    }
    if ustatus > U_ZERO_ERROR {
        intl_error_set_code(::core::ptr::null_mut(), ustatus);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Error converting input string to UTF-16\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        if php_zend_type_core::ptr_is_present(ustring2.is_null()) {
            _efree(ustring2 as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::ptr_is_present(ustring1.is_null()) {
            _efree(ustring1 as *mut ::core::ffi::c_void);
        }
        return;
    }
    let strlen_1 = grapheme_split_string(ustring1, ustring1_len, ::core::ptr::null_mut(), 0);
    let strlen_2 = grapheme_split_string(ustring2, ustring2_len, ::core::ptr::null_mut(), 0);
    let mut cleanup = |bi1: *mut UBreakIterator,
                       bi2: *mut UBreakIterator,
                       coll: *mut UCollator| {
        if php_zend_type_core::ptr_is_present(coll.is_null()) {
            ucol_close(coll);
        }
        if php_zend_type_core::ptr_is_present(bi2.is_null()) {
            ubrk_close(bi2);
        }
        if php_zend_type_core::ptr_is_present(bi1.is_null()) {
            ubrk_close(bi1);
        }
        if php_zend_type_core::ptr_is_present(ustring2.is_null()) {
            _efree(ustring2 as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::ptr_is_present(ustring1.is_null()) {
            _efree(ustring1 as *mut ::core::ffi::c_void);
        }
    };
    if php_zend_type_core::value_is_negative(strlen_1) || php_zend_type_core::value_is_negative(strlen_2) {
        retval_bool(&mut *(return_value), false);
        cleanup(
            ::core::ptr::null_mut(),
            ::core::ptr::null_mut(),
            ::core::ptr::null_mut(),
        );
        return;
    }
    if php_zend_type_core::value_is_zero(strlen_1) {
        retval_long(&mut *(return_value), strlen_2 as i64 * cost_ins);
        cleanup(
            ::core::ptr::null_mut(),
            ::core::ptr::null_mut(),
            ::core::ptr::null_mut(),
        );
        return;
    }
    if php_zend_type_core::value_is_zero(strlen_2) {
        retval_long(&mut *(return_value), strlen_1 as i64 * cost_del);
        cleanup(
            ::core::ptr::null_mut(),
            ::core::ptr::null_mut(),
            ::core::ptr::null_mut(),
        );
        return;
    }
    let bi1 = grapheme_get_break_iterator(::core::ptr::null_mut(), &raw mut ustatus);
    if ustatus > U_ZERO_ERROR {
        intl_error_set_code(::core::ptr::null_mut(), ustatus);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Error on grapheme_get_break_iterator for argument #1 ($string1)\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        cleanup(bi1, ::core::ptr::null_mut(), ::core::ptr::null_mut());
        return;
    }
    let bi2 = grapheme_get_break_iterator(::core::ptr::null_mut(), &raw mut ustatus);
    if ustatus > U_ZERO_ERROR {
        intl_error_set_code(::core::ptr::null_mut(), ustatus);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Error on grapheme_get_break_iterator for argument #2 ($string2)\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        cleanup(bi1, bi2, ::core::ptr::null_mut());
        return;
    }
    ubrk_setText(bi1, ustring1, ustring1_len, &raw mut ustatus);
    if ustatus > U_ZERO_ERROR {
        intl_error_set_code(::core::ptr::null_mut(), ustatus);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Error on ubrk_setText for argument #1 ($string1)\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        cleanup(bi1, bi2, ::core::ptr::null_mut());
        return;
    }
    ubrk_setText(bi2, ustring2, ustring2_len, &raw mut ustatus);
    if ustatus > U_ZERO_ERROR {
        intl_error_set_code(::core::ptr::null_mut(), ustatus);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Error on ubrk_setText for argument #2 ($string2)\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        cleanup(bi1, bi2, ::core::ptr::null_mut());
        return;
    }
    let collator = ucol_open(locale, &raw mut ustatus);
    if ustatus > U_ZERO_ERROR {
        intl_error_set_code(::core::ptr::null_mut(), ustatus);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Error on ucol_open\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        cleanup(bi1, bi2, collator);
        return;
    }
    // safe_femalloc(strlen_2 + 1, sizeof(zend_long), 0, fallible=true)
    let mut p1 = _safe_femalloc(strlen_2 as usize + 1, 8, 0) as *mut i64;
    if php_zend_type_core::ptr_is_absent(p1.is_null()) {
        cleanup(bi1, bi2, collator);
        return;
    }
    let mut p2 = _safe_femalloc(strlen_2 as usize + 1, 8, 0) as *mut i64;
    if php_zend_type_core::ptr_is_absent(p2.is_null()) {
        _efree(p1 as *mut ::core::ffi::c_void);
        cleanup(bi1, bi2, collator);
        return;
    }
    for i2 in 0..=strlen_2 {
        *p1.add(i2 as usize) = i2 as i64 * cost_ins;
    }
    loop {
        let current1 = ubrk_current(bi1);
        let pos1 = ubrk_next(bi1);
        if pos1 == UBRK_DONE {
            break;
        }
        *p2 = *p1 + cost_del;
        let mut i2: usize = 0;
        let mut pos2 = 0;
        while pos2 != UBRK_DONE {
            let current2 = ubrk_current(bi2);
            pos2 = ubrk_next(bi2);
            if pos2 == UBRK_DONE {
                break;
            }
            let mut c0 = if ucol_strcoll(
                collator,
                ustring1.add(current1 as usize),
                pos1 - current1,
                ustring2.add(current2 as usize),
                pos2 - current2,
            ) == UCOL_EQUAL
            {
                *p1.add(i2)
            } else {
                *p1.add(i2) + cost_rep
            };
            let c1 = *p1.add(i2 + 1) + cost_del;
            if c1 < c0 {
                c0 = c1;
            }
            let c2 = *p2.add(i2) + cost_ins;
            if c2 < c0 {
                c0 = c2;
            }
            *p2.add(i2 + 1) = c0;
            i2 += 1;
        }
        ubrk_first(bi2);
        ::core::mem::swap(&mut p1, &mut p2);
    }
    retval_long(&mut *(return_value), *p1.add(strlen_2 as usize));
    _efree(p2 as *mut ::core::ffi::c_void);
    _efree(p1 as *mut ::core::ffi::c_void);
    cleanup(bi1, bi2, collator);
}
