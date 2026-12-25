extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
#[no_mangle]
pub unsafe extern "C" fn xdebug_strndup(
    mut s: *const ::core::ffi::c_char,
    mut length: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    p = malloc((length + 1 as ::core::ffi::c_int) as size_t) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(p.is_null()) {
        return p;
    }
    if php_zend_type_core::value_is_nonzero(length) {
        memcpy(
            p as *mut ::core::ffi::c_void,
            s as *const ::core::ffi::c_void,
            length as size_t,
        );
    }
    *p.offset(length as isize) = 0 as ::core::ffi::c_char;
    return p;
}
