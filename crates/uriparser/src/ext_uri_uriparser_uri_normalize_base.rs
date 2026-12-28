pub type UriBool = ::core::ffi::c_int;
pub const URI_TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const URI_FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn uriIsUnreserved(mut code: ::core::ffi::c_int) -> UriBool {
    return if crate::uriparser_core::is_unreserved(code) { URI_TRUE } else { URI_FALSE };
}
