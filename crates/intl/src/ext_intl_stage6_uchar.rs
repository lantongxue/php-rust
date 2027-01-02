// Round 523 stage 6: IntlChar hand translation of upstream
// uchar/uchar.cpp (C++ TU, but only ICU u_*/ublock_* C API
// plus intl_error; translated to Rust binding ICU 74 C API).
// No object state: register_class_IntlChar only, constants in
// stub order (UNICODE_VERSION string, CODEPOINT_MIN/MAX,
// NO_NUMERIC_VALUE float, then the generated int table).

use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;
use crate::ext_intl_stage4_common::*;
use crate::ext_intl_stage5_common::*;
use crate::ext_intl_stage6_arginfo::*;
use crate::ext_intl_stage6_common::*;
use crate::ext_intl_stage6_consts::INTLCHAR_CONSTS;

static IntlChar_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());

/// convert_cp: string form must be exactly one UTF-8
/// codepoint (U8_NEXT); range UCHAR_MIN_VALUE..MAX_VALUE.
fn convert_cp(
    string_codepoint: *mut zend_string,
    mut int_codepoint: i64,
) -> Option<i32> {
    unsafe {
    if php_zend_type_core::ptr_is_present(string_codepoint.is_null()) {
        let bytes = zstr_bytes(string_codepoint);
        if bytes.len() > i32::MAX as usize {
            intl_error_set_code(::core::ptr::null_mut(), U_ILLEGAL_ARGUMENT_ERROR);
            intl_error_set_custom_msg(
                ::core::ptr::null_mut(),
                b"Input string is too long.\0".as_ptr() as *const ::core::ffi::c_char,
            );
            return None;
        }
        let mut i = 0usize;
        int_codepoint = u8_next(&bytes, &mut i) as i64;
        if i != bytes.len() {
            intl_error_set_code(::core::ptr::null_mut(), U_ILLEGAL_ARGUMENT_ERROR);
            intl_error_set_custom_msg(
                ::core::ptr::null_mut(),
                b"Passing a UTF-8 character for codepoint requires a string which is exactly one UTF-8 codepoint long.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
            );
            return None;
        }
    }
    if php_zend_type_core::value_is_negative(int_codepoint) || int_codepoint > 0x10FFFF {
        intl_error_set_code(::core::ptr::null_mut(), U_ILLEGAL_ARGUMENT_ERROR);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Codepoint out of range\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return None;
    }
    Some(int_codepoint as i32)
    }
}

/// U8_NEXT with ICU error semantics: invalid/truncated
/// sequences produce a negative value and advance by the
/// number of bytes ICU consumes (so the exactly-one check
/// fails for multi-byte garbage the same way upstream).
fn u8_next(s: &[u8], i: &mut usize) -> i32 {
    let len = s.len();
    let start = *i;
    if start >= len {
        *i += 1;
        return -1;
    }
    let c = s[start];
    if c < 0x80 {
        *i += 1;
        return c as i32;
    }
    // ICU utf8.h U8_NEXT: lead byte ranges and trail checks
    // via u8_nextCharSafeBody for the general case. The
    // exactly-one-codepoint contract only needs: valid
    // sequences decode; anything else consumes >=1 byte and
    // yields a negative or out-of-range value unless it is a
    // single invalid byte (then convert_cp range-checks).
    let (mut cp, need, min): (i32, usize, i32) = if (0xC2..=0xDF).contains(&c) {
        ((c & 0x1F) as i32, 1, 0x80)
    } else if (0xE0..=0xEF).contains(&c) {
        ((c & 0x0F) as i32, 2, 0x800)
    } else if (0xF0..=0xF4).contains(&c) {
        ((c & 0x07) as i32, 3, 0x10000)
    } else {
        *i += 1;
        return -1;
    };
    // ICU second-byte range restrictions (overlong/surrogate/
    // out-of-range leads consume only the lead byte).
    if start + 1 < len {
        let t = s[start + 1];
        let ok = match c {
            0xE0 => (0xA0..=0xBF).contains(&t),
            0xED => (0x80..=0x9F).contains(&t),
            0xF0 => (0x90..=0xBF).contains(&t),
            0xF4 => (0x80..=0x8F).contains(&t),
            _ => t & 0xC0 == 0x80,
        };
        if !ok {
            *i = start + 1;
            return -1;
        }
    }
    if start + need >= len {
        // truncated: ICU consumes the rest
        *i = len;
        return -1;
    }
    for k in 1..=need {
        let t = s[start + k];
        if t & 0xC0 != 0x80 {
            *i = start + k;
            return -1;
        }
        cp = (cp << 6) | (t & 0x3F) as i32;
    }
    *i = start + need + 1;
    if cp < min || cp > 0x10FFFF || (0xD800..0xE000).contains(&cp) {
        return -1;
    }
    cp
}

/// U8_APPEND_UNSAFE
fn u8_append(cp: i32) -> ([u8; 5], usize) {
    let mut buf = [0u8; 5];
    let len = if cp < 0x80 {
        buf[0] = cp as u8;
        1
    } else if cp < 0x800 {
        buf[0] = 0xC0 | (cp >> 6) as u8;
        buf[1] = 0x80 | (cp & 0x3F) as u8;
        2
    } else if cp < 0x10000 {
        buf[0] = 0xE0 | (cp >> 12) as u8;
        buf[1] = 0x80 | ((cp >> 6) & 0x3F) as u8;
        buf[2] = 0x80 | (cp & 0x3F) as u8;
        3
    } else {
        buf[0] = 0xF0 | (cp >> 18) as u8;
        buf[1] = 0x80 | ((cp >> 12) & 0x3F) as u8;
        buf[2] = 0x80 | ((cp >> 6) & 0x3F) as u8;
        buf[3] = 0x80 | (cp & 0x3F) as u8;
        4
    };
    (buf, len)
}
fn retval_cp_string(return_value: *mut zval, cp: i32) {
    unsafe {
    let (buf, len) = u8_append(cp);
    retval_stringl(
        return_value,
        buf.as_ptr() as *const ::core::ffi::c_char,
        len,
    );
    }
}

/// parse_code_point_param: single str|int arg.
/// Returns (cp, was_string); None after error/null handling
/// is the caller's (RETURN_NULL on failure).
fn parse_cp_arg(
    execute_data: *mut zend_execute_data,
) -> Option<(i32, bool)> {
    {
    let mut arg: *mut zval = ::core::ptr::null_mut();
    if php_zend_helpers::c_zend_parse_parameters1(
        num_args(execute_data),
        b"z\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut arg,
    ) == FAILURE
    {
        return None;
    }
    let (s, l) = parse_str_or_long(arg, 1)?;
    let cp = convert_cp(s, l)?;
    Some((cp, php_zend_type_core::ptr_is_present(s.is_null())))
    }
}

/// INTL_CHECK_STATUS(err, msg): true = failed (false set).
fn check_status_global(
    error: UErrorCode,
    msg: Option<&[u8]>,
    return_value: *mut zval,
) -> bool {
    unsafe {
    intl_error_set_code(::core::ptr::null_mut(), error);
    if php_zend_type_core::value_is_positive(error) {
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            msg.map(|m| m.as_ptr() as *const ::core::ffi::c_char)
                .unwrap_or(::core::ptr::null()),
        );
        retval_bool(&mut *(return_value), false);
        return true;
    }
    false
    }
}
/// INTL_CHECK_STATUS_OR_NULL
fn check_status_or_null(
    error: UErrorCode,
    msg: Option<&[u8]>,
    return_value: *mut zval,
) -> bool {
    unsafe {
    intl_error_set_code(::core::ptr::null_mut(), error);
    if php_zend_type_core::value_is_positive(error) {
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            msg.map(|m| m.as_ptr() as *const ::core::ffi::c_char)
                .unwrap_or(::core::ptr::null()),
        );
        retval_null(&mut *(return_value));
        return true;
    }
    false
    }
}

pub fn zim_IntlChar_chr(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    intl_error_reset(::core::ptr::null_mut());
    let Some((cp, _)) = parse_cp_arg(execute_data) else {
        if eg_exception().is_null() {
            retval_null(&mut *(return_value));
        }
        return;
    };
    retval_cp_string(return_value, cp);
    }
}
pub fn zim_IntlChar_ord(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    intl_error_reset(::core::ptr::null_mut());
    let Some((cp, _)) = parse_cp_arg(execute_data) else {
        if eg_exception().is_null() {
            retval_null(&mut *(return_value));
        }
        return;
    };
    retval_long(&mut *(return_value), cp as i64);
    }
}

/// cp + long second arg (hasBinaryProperty/getIntPropertyValue)
fn cp_and_long(
    execute_data: *mut zend_execute_data,
) -> Option<(i32, i64)> {
    {
    let mut arg: *mut zval = ::core::ptr::null_mut();
    let mut prop: i64 = 0;
    if php_zend_helpers::c_zend_parse_parameters2(
        num_args(execute_data),
        b"zl\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut arg,
        &raw mut prop,
    ) == FAILURE
    {
        return None;
    }
    let (s, l) = parse_str_or_long(arg, 1)?;
    Some((convert_cp(s, l)?, prop))
    }
}

pub fn zim_IntlChar_hasBinaryProperty(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    intl_error_reset(::core::ptr::null_mut());
    let Some((cp, prop)) = cp_and_long(execute_data) else {
        if eg_exception().is_null() {
            retval_null(&mut *(return_value));
        }
        return;
    };
    retval_bool(&mut *(return_value), u_hasBinaryProperty(cp, prop as i32) != 0);
    }
}
pub fn zim_IntlChar_getIntPropertyValue(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    intl_error_reset(::core::ptr::null_mut());
    let Some((cp, prop)) = cp_and_long(execute_data) else {
        if eg_exception().is_null() {
            retval_null(&mut *(return_value));
        }
        return;
    };
    retval_long(&mut *(return_value), u_getIntPropertyValue(cp, prop as i32) as i64);
    }
}
pub fn zim_IntlChar_getIntPropertyMinValue(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut prop: i64 = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut prop,
    ) == FAILURE
    {
        return;
    }
    retval_long(&mut *(return_value), u_getIntPropertyMinValue(prop as i32) as i64);
    }
}
pub fn zim_IntlChar_getIntPropertyMaxValue(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut prop: i64 = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut prop,
    ) == FAILURE
    {
        return;
    }
    retval_long(&mut *(return_value), u_getIntPropertyMaxValue(prop as i32) as i64);
    }
}
pub fn zim_IntlChar_getNumericValue(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    intl_error_reset(::core::ptr::null_mut());
    let Some((cp, _)) = parse_cp_arg(execute_data) else {
        if eg_exception().is_null() {
            retval_null(&mut *(return_value));
        }
        return;
    };
    retval_double(&mut *(return_value), u_getNumericValue(cp));
    }
}
pub fn zim_IntlChar_getBlockCode(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    intl_error_reset(::core::ptr::null_mut());
    let Some((cp, _)) = parse_cp_arg(execute_data) else {
        if eg_exception().is_null() {
            retval_null(&mut *(return_value));
        }
        return;
    };
    retval_long(&mut *(return_value), ublock_getCode(cp) as i64);
    }
}

// ---- enum callbacks ----

#[repr(C)]
struct enum_data {
    fci: zend_fcall_info,
    fcc: zend_fcall_info_cache,
}
fn enum_char_type_callback(
    context: *mut enum_data,
    start: i32,
    limit: i32,
    type_: i32,
) -> i8 {
    unsafe {
    let mut retval = zval {
        value: zend_value { lval: 0 },
        u1: IS_NULL,
        u2: 0,
    };
    let mut args = [zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    }; 3];
    retval_long(&mut args[0], start as i64);
    retval_long(&mut args[1], limit as i64);
    retval_long(&mut args[2], type_ as i64);
    (*context).fci.retval = &raw mut retval;
    (*context).fci.param_count = 3;
    (*context).fci.params = args.as_mut_ptr();
    if zend_call_function(&raw mut (*context).fci, &raw mut (*context).fcc) == FAILURE {
        intl_error_set_code(::core::ptr::null_mut(), U_INTERNAL_PROGRAM_ERROR);
        intl_errors_set_custom_msg(
            ::core::ptr::null_mut(),
            b"enumCharTypes callback failed\0".as_ptr() as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(&raw mut retval);
        return 0;
    }
    zval_ptr_dtor(&raw mut retval);
    1
    }
}
pub fn zim_IntlChar_enumCharTypes(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    unsafe {
    let mut context = enum_data {
        fci: empty_fci(),
        fcc: empty_fcc(),
    };
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"f\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut context.fci,
        &raw mut context.fcc,
    ) == FAILURE
    {
        return;
    }
    u_enumCharTypes(
        enum_char_type_callback as *mut ::core::ffi::c_void,
        &raw mut context as *mut ::core::ffi::c_void,
    );
    zend_release_fcall_info_cache(&raw mut context.fcc);
    }
}

fn enum_char_names_callback(
    context: *mut enum_data,
    code: i32,
    name_choice: i32,
    name: *const ::core::ffi::c_char,
    length: i32,
) -> i8 {
    unsafe {
    let mut retval = zval {
        value: zend_value { lval: 0 },
        u1: IS_NULL,
        u2: 0,
    };
    let mut args = [zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    }; 3];
    retval_long(&mut args[0], code as i64);
    retval_long(&mut args[1], name_choice as i64);
    retval_stringl(&raw mut args[2], name, length as usize);
    (*context).fci.retval = &raw mut retval;
    (*context).fci.param_count = 3;
    (*context).fci.params = args.as_mut_ptr();
    if zend_call_function(&raw mut (*context).fci, &raw mut (*context).fcc) == FAILURE {
        intl_error_set_code(::core::ptr::null_mut(), U_INTERNAL_PROGRAM_ERROR);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"enumCharNames callback failed\0".as_ptr() as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(&raw mut retval);
        zval_ptr_dtor(&raw mut args[2]);
        return 0;
    }
    zval_ptr_dtor(&raw mut retval);
    zval_ptr_dtor(&raw mut args[2]);
    1
    }
}
pub fn zim_IntlChar_enumCharNames(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut start_arg: *mut zval = ::core::ptr::null_mut();
    let mut limit_arg: *mut zval = ::core::ptr::null_mut();
    let mut context = enum_data {
        fci: empty_fci(),
        fcc: empty_fcc(),
    };
    let mut name_choice: i64 = 0; // U_UNICODE_CHAR_NAME
    let mut error: UErrorCode = U_ZERO_ERROR;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"zzf|l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut start_arg,
        &raw mut limit_arg,
        &raw mut context.fci,
        &raw mut context.fcc,
        &raw mut name_choice,
    ) == FAILURE
    {
        return;
    }
    let parsed = (|| {
        let (ss, sl) = parse_str_or_long(start_arg, 1)?;
        let start = convert_cp(ss, sl)?;
        let (ls, ll) = parse_str_or_long(limit_arg, 2)?;
        let limit = convert_cp(ls, ll)?;
        Some((start, limit))
    })();
    let Some((start, limit)) = parsed else {
        zend_release_fcall_info_cache(&raw mut context.fcc);
        if eg_exception().is_null() {
            retval_bool(&mut *(return_value), false);
        }
        return;
    };
    u_enumCharNames(
        start,
        limit,
        enum_char_names_callback as *mut ::core::ffi::c_void,
        &raw mut context as *mut ::core::ffi::c_void,
        name_choice as i32,
        &raw mut error,
    );
    zend_release_fcall_info_cache(&raw mut context.fcc);
    if check_status_global(error, None, return_value) {
        return;
    }
    retval_bool(&mut *(return_value), true);
    }
}

pub fn zim_IntlChar_charName(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut arg: *mut zval = ::core::ptr::null_mut();
    let mut name_choice: i64 = 0;
    let mut error: UErrorCode = U_ZERO_ERROR;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"z|l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut arg,
        &raw mut name_choice,
    ) == FAILURE
    {
        return;
    }
    let Some((s, l)) = parse_str_or_long(arg, 1) else {
        return;
    };
    let Some(cp) = convert_cp(s, l) else {
        retval_null(&mut *(return_value));
        return;
    };
    let buffer_len = u_charName(
        cp,
        name_choice as i32,
        ::core::ptr::null_mut(),
        0,
        &raw mut error,
    );
    let buffer = zend_string_alloc(buffer_len.max(0) as usize, false);
    error = U_ZERO_ERROR;
    let written = u_charName(
        cp,
        name_choice as i32,
        zstr_val(buffer),
        zstr_len(buffer) as i32 + 1,
        &raw mut error,
    );
    let _ = written;
    if php_zend_type_core::value_is_positive(error) {
        zend_string_efree(buffer);
        check_status_or_null(error, Some(b"Failure getting character name\0"), return_value);
        return;
    }
    *zstr_val(buffer).add(zstr_len(buffer)) = 0;
    retval_str(return_value, buffer);
    }
}

pub fn zim_IntlChar_charFromName(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut name_len: usize = 0;
    let mut name_choice: i64 = 0;
    let mut error: UErrorCode = U_ZERO_ERROR;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"s|l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
        &raw mut name_choice,
    ) == FAILURE
    {
        return;
    }
    let ret = u_charFromName(name_choice as i32, name, &raw mut error);
    if check_status_or_null(error, None, return_value) {
        return;
    }
    retval_long(&mut *(return_value), ret as i64);
    }
}

pub fn zim_IntlChar_getPropertyName(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut property: i64 = 0;
    let mut name_choice: i64 = 1; // U_LONG_PROPERTY_NAME
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"l|l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut property,
        &raw mut name_choice,
    ) == FAILURE
    {
        return;
    }
    let ret = u_getPropertyName(property as i32, name_choice as i32);
    if php_zend_type_core::ptr_is_present(ret.is_null()) {
        retval_stringl(return_value, ret, libc_strlen(ret));
    } else {
        intl_error_set_code(::core::ptr::null_mut(), U_ILLEGAL_ARGUMENT_ERROR);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Failed to get property name\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
    }
    }
}
pub fn zim_IntlChar_getPropertyEnum(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut alias: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut alias_len: usize = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"s\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut alias,
        &raw mut alias_len,
    ) == FAILURE
    {
        return;
    }
    retval_long(&mut *(return_value), u_getPropertyEnum(alias) as i64);
    }
}
pub fn zim_IntlChar_getPropertyValueName(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut property: i64 = 0;
    let mut value: i64 = 0;
    let mut name_choice: i64 = 1;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"ll|l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut property,
        &raw mut value,
        &raw mut name_choice,
    ) == FAILURE
    {
        return;
    }
    let ret = u_getPropertyValueName(property as i32, value as i32, name_choice as i32);
    if php_zend_type_core::ptr_is_present(ret.is_null()) {
        retval_stringl(return_value, ret, libc_strlen(ret));
    } else {
        intl_error_set_code(::core::ptr::null_mut(), U_ILLEGAL_ARGUMENT_ERROR);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Failed to get property name\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
    }
    }
}
pub fn zim_IntlChar_getPropertyValueEnum(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut property: i64 = 0;
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut name_len: usize = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"ls\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut property,
        &raw mut name,
        &raw mut name_len,
    ) == FAILURE
    {
        return;
    }
    retval_long(&mut *(return_value), u_getPropertyValueEnum(property as i32, name) as i64);
    }
}

/// cp + optional long, string-form aware (foldCase/digit)
fn cp_and_opt_long(
    execute_data: *mut zend_execute_data,
    default: i64,
) -> Option<(i32, bool, i64)> {
    {
    let mut arg: *mut zval = ::core::ptr::null_mut();
    let mut opt: i64 = default;
    if php_zend_helpers::c_zend_parse_parameters2(
        num_args(execute_data),
        b"z|l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut arg,
        &raw mut opt,
    ) == FAILURE
    {
        return None;
    }
    let (s, l) = parse_str_or_long(arg, 1)?;
    Some((convert_cp(s, l)?, php_zend_type_core::ptr_is_present(s.is_null()), opt))
    }
}

pub fn zim_IntlChar_foldCase(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    intl_error_reset(::core::ptr::null_mut());
    let Some((cp, was_string, options)) = cp_and_opt_long(execute_data, 0) else {
        if eg_exception().is_null() {
            retval_null(&mut *(return_value));
        }
        return;
    };
    let ret = u_foldCase(cp, options as u32);
    if was_string {
        retval_cp_string(return_value, ret);
    } else {
        retval_long(&mut *(return_value), ret as i64);
    }
    }
}
pub fn zim_IntlChar_digit(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    intl_error_reset(::core::ptr::null_mut());
    let Some((cp, _, radix)) = cp_and_opt_long(execute_data, 10) else {
        if eg_exception().is_null() {
            retval_null(&mut *(return_value));
        }
        return;
    };
    let ret = u_digit(cp, radix as i8);
    if php_zend_type_core::value_is_negative(ret) {
        intl_error_set_code(::core::ptr::null_mut(), U_ILLEGAL_ARGUMENT_ERROR);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Invalid digit\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    retval_long(&mut *(return_value), ret as i64);
    }
}
pub fn zim_IntlChar_forDigit(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut digit: i64 = 0;
    let mut radix: i64 = 10;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"l|l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut digit,
        &raw mut radix,
    ) == FAILURE
    {
        return;
    }
    retval_long(&mut *(return_value), u_forDigit(digit as i32, radix as i8) as i64);
    }
}

fn retval_version(return_value: *mut zval, version: [u8; 4]) {
    {
    array_init(return_value);
    for v in version {
        add_next_index_long(return_value, v as i64);
    }
    }
}
pub fn zim_IntlChar_charAge(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    intl_error_reset(::core::ptr::null_mut());
    let Some((cp, _)) = parse_cp_arg(execute_data) else {
        if eg_exception().is_null() {
            retval_null(&mut *(return_value));
        }
        return;
    };
    let mut version = [0u8; 4];
    u_charAge(cp, version.as_mut_ptr());
    retval_version(return_value, version);
    }
}
pub fn zim_IntlChar_getUnicodeVersion(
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
    let mut version = [0u8; 4];
    u_getUnicodeVersion(version.as_mut_ptr());
    retval_version(return_value, version);
    }
}

pub fn zim_IntlChar_getFC_NFKC_Closure(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut error: UErrorCode = U_ZERO_ERROR;
    intl_error_reset(::core::ptr::null_mut());
    let Some((cp, _)) = parse_cp_arg(execute_data) else {
        if eg_exception().is_null() {
            retval_null(&mut *(return_value));
        }
        return;
    };
    let mut closure_len = u_getFC_NFKC_Closure(
        cp,
        ::core::ptr::null_mut(),
        0,
        &raw mut error,
    );
    if php_zend_type_core::value_is_zero(closure_len) {
        retval_empty_string(return_value);
        return;
    }
    let closure = _safe_emalloc(2, (closure_len + 1) as usize, 0) as *mut u16;
    error = U_ZERO_ERROR;
    closure_len = u_getFC_NFKC_Closure(cp, closure, closure_len, &raw mut error);
    if php_zend_type_core::value_is_positive(error) {
        _efree(closure as *mut ::core::ffi::c_void);
        check_status_global(error, Some(b"Failed getting closure\0"), return_value);
        return;
    }
    error = U_ZERO_ERROR;
    let u8str = intl_convert_utf16_to_utf8(closure, closure_len, &raw mut error);
    _efree(closure as *mut ::core::ffi::c_void);
    if check_status_global(
        error,
        Some(b"Failed converting output to UTF8\0"),
        return_value,
    ) {
        return;
    }
    retval_str(return_value, u8str);
    }
}

// IC_BOOL_METHOD_CHAR / IC_INT_METHOD_CHAR / IC_CHAR_METHOD_CHAR
macro_rules! bool_method {
    ($name:ident, $icu:ident) => {
        #[no_mangle]
        pub fn $name(
            execute_data: *mut zend_execute_data,
            return_value: *mut zval,
        ) {
            unsafe {
            intl_error_reset(::core::ptr::null_mut());
            let Some((cp, _)) = parse_cp_arg(execute_data) else {
                if eg_exception().is_null() {
                    retval_null(&mut *(return_value));
                }
                return;
            };
            retval_bool(&mut *(return_value), $icu(cp) != 0);
                    }
        }
    };
}
bool_method!(zim_IntlChar_isUAlphabetic, u_isUAlphabetic);
bool_method!(zim_IntlChar_isULowercase, u_isULowercase);
bool_method!(zim_IntlChar_isUUppercase, u_isUUppercase);
bool_method!(zim_IntlChar_isUWhiteSpace, u_isUWhiteSpace);
bool_method!(zim_IntlChar_islower, u_islower);
bool_method!(zim_IntlChar_isupper, u_isupper);
bool_method!(zim_IntlChar_istitle, u_istitle);
bool_method!(zim_IntlChar_isdigit, u_isdigit);
bool_method!(zim_IntlChar_isalpha, u_isalpha);
bool_method!(zim_IntlChar_isalnum, u_isalnum);
bool_method!(zim_IntlChar_isxdigit, u_isxdigit);
bool_method!(zim_IntlChar_ispunct, u_ispunct);
bool_method!(zim_IntlChar_isgraph, u_isgraph);
bool_method!(zim_IntlChar_isblank, u_isblank);
bool_method!(zim_IntlChar_isdefined, u_isdefined);
bool_method!(zim_IntlChar_isspace, u_isspace);
bool_method!(zim_IntlChar_isJavaSpaceChar, u_isJavaSpaceChar);
bool_method!(zim_IntlChar_isWhitespace, u_isWhitespace);
bool_method!(zim_IntlChar_iscntrl, u_iscntrl);
bool_method!(zim_IntlChar_isISOControl, u_isISOControl);
bool_method!(zim_IntlChar_isprint, u_isprint);
bool_method!(zim_IntlChar_isbase, u_isbase);
bool_method!(zim_IntlChar_isMirrored, u_isMirrored);
bool_method!(zim_IntlChar_isIDStart, u_isIDStart);
bool_method!(zim_IntlChar_isIDPart, u_isIDPart);
bool_method!(zim_IntlChar_isIDIgnorable, u_isIDIgnorable);
bool_method!(zim_IntlChar_isJavaIDStart, u_isJavaIDStart);
bool_method!(zim_IntlChar_isJavaIDPart, u_isJavaIDPart);

macro_rules! int_method {
    ($name:ident, $icu:ident) => {
        #[no_mangle]
        pub fn $name(
            execute_data: *mut zend_execute_data,
            return_value: *mut zval,
        ) {
            unsafe {
            intl_error_reset(::core::ptr::null_mut());
            let Some((cp, _)) = parse_cp_arg(execute_data) else {
                if eg_exception().is_null() {
                    retval_null(&mut *(return_value));
                }
                return;
            };
            retval_long(&mut *(return_value), $icu(cp) as i64);
                    }
        }
    };
}
int_method!(zim_IntlChar_charDirection, u_charDirection);
int_method!(zim_IntlChar_charType, u_charType);
int_method!(zim_IntlChar_getCombiningClass, u_getCombiningClass);
int_method!(zim_IntlChar_charDigitValue, u_charDigitValue);

macro_rules! char_method {
    ($name:ident, $icu:ident) => {
        #[no_mangle]
        pub fn $name(
            execute_data: *mut zend_execute_data,
            return_value: *mut zval,
        ) {
            unsafe {
            intl_error_reset(::core::ptr::null_mut());
            let Some((cp, was_string)) = parse_cp_arg(execute_data) else {
                if eg_exception().is_null() {
                    retval_null(&mut *(return_value));
                }
                return;
            };
            let ret = $icu(cp);
            if was_string {
                retval_cp_string(return_value, ret);
            } else {
                retval_long(&mut *(return_value), ret as i64);
            }
                    }
        }
    };
}
char_method!(zim_IntlChar_charMirror, u_charMirror);
char_method!(zim_IntlChar_tolower, u_tolower);
char_method!(zim_IntlChar_toupper, u_toupper);
char_method!(zim_IntlChar_totitle, u_totitle);
char_method!(zim_IntlChar_getBidiPairedBracket, u_getBidiPairedBracket);

/// php_uchar_minit: register_class_IntlChar()
pub fn php_uchar_minit(
    _type: ::core::ffi::c_int,
    _module_number: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let ce = register_internal_class(
        b"IntlChar\0",
        &raw const CLASS_INTLCHAR_METHODS as *const zend_function_entry,
        0,
    );
    IntlChar_ce_ptr.set(ce);
    // Stub order: UNICODE_VERSION, CODEPOINT_MIN,
    // CODEPOINT_MAX, NO_NUMERIC_VALUE, then the rest.
    declare_string_const(ce, b"UNICODE_VERSION\0", b"15.1\0");
    declare_long_const(ce, INTLCHAR_CONSTS[0].0, INTLCHAR_CONSTS[0].1);
    declare_long_const(ce, INTLCHAR_CONSTS[1].0, INTLCHAR_CONSTS[1].1);
    declare_double_const(ce, b"NO_NUMERIC_VALUE\0", -123456789.0);
    for (name, value) in &INTLCHAR_CONSTS[2..] {
        declare_long_const(ce, name, php_zend_helpers::ptr_read(value));
    }
    SUCCESS
    }
