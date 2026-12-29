use php_zend_helpers::sys::{strdup};

pub unsafe fn xdebug_normalize_path_char(
    mut path: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    return strdup(path);
}
