use php_zend_helpers::core_api::{php_error_docref};

pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const E_WARNING: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << 1 as ::core::ffi::c_long;
pub fn overflow2(
    mut a: ::core::ffi::c_int,
    mut b: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    {
    if a <= 0 as ::core::ffi::c_int || b <= 0 as ::core::ffi::c_int {
        php_zend_helpers::c_php_error_docref0(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"One parameter to a memory allocation multiplication is negative or zero, failing operation gracefully\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return 1 as ::core::ffi::c_int;
    }
    if a > INT_MAX / b {
        php_zend_helpers::c_php_error_docref0(
            ::core::ptr::null::<::core::ffi::c_char>(),
            E_WARNING,
            b"Product of memory allocation multiplication would exceed INT_MAX, failing operation gracefully\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return 1 as ::core::ffi::c_int;
    }
    return 0 as ::core::ffi::c_int;
    }
}
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
