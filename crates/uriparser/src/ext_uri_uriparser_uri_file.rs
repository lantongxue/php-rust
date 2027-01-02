use crate::ext_uri_uriparser_uri_escape::uriEscapeExA;
use php_zend_helpers::sys::{memcpy, strlen, strncmp};
use crate::ext_uri_uriparser_uri_escape::uriUnescapeInPlaceExA;
use crate::ext_uri_uriparser_uri_escape::uriEscapeExW;
use crate::ext_uri_uriparser_uri_escape::uriUnescapeInPlaceExW;
unsafe extern "C" {
    fn wcsncmp(
        __s1: *const wchar_t,
        __s2: *const wchar_t,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn wcslen(__s: *const wchar_t) -> ::core::ffi::c_ulong;
}
pub type UriBool = ::core::ffi::c_int;
pub type size_t = usize;
pub type wchar_t = i32;
pub type UriBreakConversionEnum = ::core::ffi::c_uint;
pub const URI_BR_DONT_TOUCH: UriBreakConversionEnum = 3;
pub const URI_BR_TO_MAC: UriBreakConversionEnum = 2;
pub const URI_BR_TO_WINDOWS: UriBreakConversionEnum = 1;
pub const URI_BR_TO_UNIX: UriBreakConversionEnum = 0;
pub const URI_BR_TO_CR: UriBreakConversionEnum = 2;
pub const URI_BR_TO_CRLF: UriBreakConversionEnum = 1;
pub const URI_BR_TO_LF: UriBreakConversionEnum = 0;
pub type UriBreakConversion = UriBreakConversionEnum;
pub const URI_TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const URI_FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URI_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URI_ERROR_NULL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const URI_ERROR_OUTPUT_TOO_LARGE: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const SIZE_MAX: usize = usize::MAX;












