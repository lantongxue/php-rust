// Round 519 stage 2: hand translation of ext/intl/idn/idn.cpp
// (C++ has no c2rust path; bind ICU 74 via its C API
// uidna_*_74, never compile/link ext/intl C++ as-is).

use crate::ext_intl_stage2_common::*;

#[repr(C)]
pub struct UIDNA {
    _private: [u8; 0],
}
// UIDNAInfo { int16_t size; UBool isTransitionalDifferent;
//             UBool reservedB3; uint32_t errors; ... }
#[repr(C)]
struct UIDNAInfo {
    size: i16,
    is_transitional_different: i8,
    reserved_b3: i8,
    errors: u32,
    reserved_c: [i32; 2],
}

const INTL_IDN_TO_ASCII: i32 = 0;
const INTL_IDN_TO_UTF8: i32 = 1;
const INTL_IDN_VARIANT_UTS46: i64 = 1;

extern "C" {
    #[link_name = "uidna_openUTS46_74"]
    fn uidna_openUTS46(options: u32, status: *mut UErrorCode) -> *mut UIDNA;
    #[link_name = "uidna_close_74"]
    fn uidna_close(idna: *mut UIDNA);
    #[link_name = "uidna_nameToASCII_UTF8_74"]
    fn uidna_nameToASCII_UTF8(
        idna: *const UIDNA,
        name: *const ::core::ffi::c_char,
        length: i32,
        dest: *mut ::core::ffi::c_char,
        capacity: i32,
        info: *mut UIDNAInfo,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "uidna_nameToUnicodeUTF8_74"]
    fn uidna_nameToUnicodeUTF8(
        idna: *const UIDNA,
        name: *const ::core::ffi::c_char,
        length: i32,
        dest: *mut ::core::ffi::c_char,
        capacity: i32,
        info: *mut UIDNAInfo,
        status: *mut UErrorCode,
    ) -> i32;
}

// php_intl_idn_check_status
fn php_intl_idn_check_status(err: UErrorCode, msg: &[u8]) -> i32 {
    unsafe {
    intl_error_set_code(::core::ptr::null_mut(), err);
    if err > U_ZERO_ERROR {
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            msg.as_ptr() as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    SUCCESS
    }
}

// php_intl_idn_to_46
fn php_intl_idn_to_46(
    return_value: *mut zval,
    domain: *mut zend_string,
    option: u32,
    mode: i32,
    idna_info: *mut zval,
) {
    unsafe {
    let mut status: UErrorCode = U_ZERO_ERROR;
    // UIDNA_INFO_INITIALIZER: size = sizeof(UIDNAInfo)
    let mut info = UIDNAInfo {
        size: ::core::mem::size_of::<UIDNAInfo>() as i16,
        is_transitional_different: 0,
        reserved_b3: 0,
        errors: 0,
        reserved_c: [0; 2],
    };
    let uts46 = uidna_openUTS46(option, &raw mut status);
    if php_intl_idn_check_status(status, b"failed to open UIDNA instance\0") == FAILURE {
        retval_bool(&mut *(return_value), false);
        return;
    }
    let (buffer_capac, len);
    let buffer: *mut zend_string;
    if mode == INTL_IDN_TO_ASCII {
        buffer_capac = 255;
        buffer = zend_string_alloc(buffer_capac as usize, false);
        len = uidna_nameToASCII_UTF8(
            uts46,
            zstr_val(domain),
            zstr_len(domain) as i32,
            zstr_val(buffer),
            buffer_capac,
            &raw mut info,
            &raw mut status,
        );
    } else {
        buffer_capac = 252 * 4;
        buffer = zend_string_alloc(buffer_capac as usize, false);
        len = uidna_nameToUnicodeUTF8(
            uts46,
            zstr_val(domain),
            zstr_len(domain) as i32,
            zstr_val(buffer),
            buffer_capac,
            &raw mut info,
            &raw mut status,
        );
    }
    if len >= buffer_capac
        || php_intl_idn_check_status(status, b"failed to convert name\0") == FAILURE
    {
        uidna_close(uts46);
        zend_string_efree(buffer);
        retval_bool(&mut *(return_value), false);
        return;
    }
    *zstr_val(buffer).add(len as usize) = 0;
    zstr_set_len(buffer, len as usize);
    if php_zend_type_core::ptr_is_present(idna_info.is_null()) {
        add_assoc_str_ex(
            idna_info,
            b"result\0".as_ptr() as *const ::core::ffi::c_char,
            6,
            zend_string_copy(buffer),
        );
        add_assoc_bool_ex(
            idna_info,
            b"isTransitionalDifferent\0".as_ptr() as *const ::core::ffi::c_char,
            23,
            php_zend_type_core::value_is_nonzero(info.is_transitional_different),
        );
        add_assoc_long_ex(
            idna_info,
            b"errors\0".as_ptr() as *const ::core::ffi::c_char,
            6,
            info.errors as i64,
        );
    }
    if php_zend_type_core::value_is_zero(info.errors) {
        retval_str(return_value, buffer);
    } else {
        zend_string_release_ex(buffer, false);
        retval_bool(&mut *(return_value), false);
    }
    uidna_close(uts46);
    }
}

// php_intl_idn_handoff
fn php_intl_idn_handoff(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
    mode: i32,
) {
    unsafe {
    let mut domain: *mut zend_string = ::core::ptr::null_mut();
    let mut option: i64 = 0; // UIDNA_DEFAULT
    let mut variant: i64 = INTL_IDN_VARIANT_UTS46;
    let mut idna_info: *mut zval = ::core::ptr::null_mut();
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"S|llz\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut domain,
        &raw mut option,
        &raw mut variant,
        &raw mut idna_info,
    ) == FAILURE
    {
        return;
    }
    if zstr_len(domain) == 0 {
        zend_argument_must_not_be_empty_error(1);
        return;
    }
    if !crate::intl_core::idn_domain_len_valid(zstr_len(domain)) {
        zend_argument_value_error(
            1,
            b"must be less than %d bytes\0".as_ptr() as *const ::core::ffi::c_char,
            i32::MAX,
        );
        return;
    }
    if !crate::intl_core::idn_variant_valid(variant) {
        // Upstream message says INTL_IDNA_VARIANT_UTS46, arg 2.
        zend_argument_value_error(
            2,
            b"must be INTL_IDNA_VARIANT_UTS46\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::ptr_is_present(idna_info.is_null()) {
        idna_info = zend_try_array_init(idna_info);
        if php_zend_type_core::ptr_is_absent(idna_info.is_null()) {
            return;
        }
    }
    php_intl_idn_to_46(return_value, domain, option as u32, mode, idna_info);
    }
}

/// PHP_FUNCTION(idn_to_ascii)
pub fn zif_idn_to_ascii(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    php_intl_idn_handoff(execute_data, return_value, INTL_IDN_TO_ASCII);
    }
}

/// PHP_FUNCTION(idn_to_utf8)
pub fn zif_idn_to_utf8(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    php_intl_idn_handoff(execute_data, return_value, INTL_IDN_TO_UTF8);
    }
}
