// Round 518 stage 1: hand translation of ext/intl/intl_convertcpp.cpp
// (C++ has no c2rust path; user decision: translate C/C++ to Rust,
// bind ICU via its C API, never compile/link ext/intl C++ as-is).
//
// Upstream operates on icu::UnicodeString; the Rust equivalent of
// that value is Vec<u16> (UTF-16 code units, no terminator), with
// None playing the role of a bogus UnicodeString. No stage-1
// caller exists yet (the C++ groups that use these land in later
// stages); the functions are translated now so those stages bind
// to them unchanged.

use crate::ext_intl_stage2_common::zend_string_alloc;
use crate::ext_intl_stage2_common::zend_string_free;
pub type zend_string = php_zend_layout::ZendStringV2;

type UErrorCode = i32;
const U_ZERO_ERROR: UErrorCode = 0;
const U_BUFFER_OVERFLOW_ERROR: UErrorCode = 15;
const SUCCESS: ::core::ffi::c_int = 0;
const FAILURE: ::core::ffi::c_int = -1;

unsafe extern "C" {
    safe fn zend_string_truncate(
        s: *mut zend_string,
        len: usize,
        persistent: bool,
    ) -> *mut zend_string;
    #[link_name = "u_strFromUTF8WithSub_74"]
    fn u_strFromUTF8WithSub(
        dest: *mut u16,
        dest_capacity: i32,
        p_dest_length: *mut i32,
        src: *const ::core::ffi::c_char,
        src_length: i32,
        subchar: i32,
        p_num_substitutions: *mut i32,
        p_error_code: *mut UErrorCode,
    ) -> *mut u16;
    #[link_name = "u_strToUTF8WithSub_74"]
    fn u_strToUTF8WithSub(
        dest: *mut ::core::ffi::c_char,
        dest_capacity: i32,
        p_dest_length: *mut i32,
        src: *const u16,
        src_length: i32,
        subchar: i32,
        p_num_substitutions: *mut i32,
        p_error_code: *mut UErrorCode,
    ) -> *mut ::core::ffi::c_char;
    safe fn zend_string_init(
        str_0: *const ::core::ffi::c_char,
        len: usize,
        persistent: bool,
    ) -> *mut zend_string;
}

/// intl_stringFromChar(UnicodeString &ret, char *str, size_t
/// str_len, UErrorCode *status) -> int
#[allow(non_snake_case)]
pub fn intl_stringFromChar(
    ret: &mut Option<Vec<u16>>,
    str_: *const ::core::ffi::c_char,
    str_len: usize,
    status: *mut UErrorCode,
) -> ::core::ffi::c_int {
    unsafe {
    if str_len > i32::MAX as usize {
        *status = U_BUFFER_OVERFLOW_ERROR;
        *ret = None; // ret.setToBogus()
        return FAILURE;
    }
    // UTF-16 units <= UTF-8 units, +1 for the terminator.
    let capacity = str_len as i32 + 1;
    let mut buf = vec![0u16; capacity as usize];
    let mut utf16_len: i32 = 0;
    *status = U_ZERO_ERROR;
    u_strFromUTF8WithSub(
        buf.as_mut_ptr(),
        capacity,
        &raw mut utf16_len,
        str_,
        str_len as i32,
        -1, // U_SENTINEL: no substitution
        ::core::ptr::null_mut(),
        status,
    );
    if *status > U_ZERO_ERROR {
        *ret = None;
        return FAILURE;
    }
    buf.truncate(utf16_len as usize);
    *ret = Some(buf);
    SUCCESS
    }
}

/// intl_charFromString(const UnicodeString &from, UErrorCode
/// *status) -> zend_string*
#[allow(non_snake_case)]
pub fn intl_charFromString(
    from: &Option<Vec<u16>>,
    status: *mut UErrorCode,
) -> *mut zend_string {
    unsafe {
    let from = match from {
        Some(v) => v,
        None => return ::core::ptr::null_mut(), // isBogus()
    };
    if from.len() > (i32::MAX / 3) as usize {
        *status = U_BUFFER_OVERFLOW_ERROR;
        return ::core::ptr::null_mut();
    }
    let capacity = (from.len() * 3) as i32;
    if from.is_empty() {
        // ZSTR_EMPTY_ALLOC()
        return zend_string_init(b"\0".as_ptr() as *const ::core::ffi::c_char, 0, false);
    }
    let u8res = zend_string_alloc(capacity as usize, false);
    // ZSTR_VAL(u8res): zend_string header is 24 bytes (gc, h, len).
    let val = (u8res as *mut u8).add(24) as *mut ::core::ffi::c_char;
    let mut actual_len: i32 = 0;
    u_strToUTF8WithSub(
        val,
        capacity,
        &raw mut actual_len,
        from.as_ptr(),
        from.len() as i32,
        -1, // U_SENTINEL
        ::core::ptr::null_mut(),
        status,
    );
    if *status > U_ZERO_ERROR {
        zend_string_free(u8res);
        return ::core::ptr::null_mut();
    }
    zend_string_truncate(u8res, actual_len as usize, false)
    }
}
