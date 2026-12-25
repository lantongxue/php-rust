extern "C" {
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_normalize_path_char(
    mut path: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    return strdup(path);
}
