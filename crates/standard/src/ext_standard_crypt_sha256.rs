extern "C" {
    fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
}
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type zend_ulong = uint64_t;
pub unsafe extern "C" fn php_sha256_crypt_r(
    key: *const ::core::ffi::c_char,
    salt: *const ::core::ffi::c_char,
    buffer: *mut ::core::ffi::c_char,
    buflen: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    // Thin adapter: the scheme lives in the forbid(unsafe_code)
    // crypt_core; here we only take the C strings and honour the
    // output buffer contract (NULL when it cannot hold the result
    // plus its NUL terminator, as the C code did).
    let key = ::core::slice::from_raw_parts(key.cast::<u8>(), strlen(key));
    let salt = ::core::slice::from_raw_parts(salt.cast::<u8>(), strlen(salt));
    match crate::crypt_core::sha256_crypt(key, salt) {
        Some(out) if php_zend_type_core::value_is_positive(buflen) && out.len() + 1 <= buflen as usize => {
            ::core::ptr::copy_nonoverlapping(
                out.as_ptr().cast::<::core::ffi::c_char>(),
                buffer,
                out.len(),
            );
            *buffer.add(out.len()) = 0;
            buffer
        }
        _ => ::core::ptr::null_mut(),
    }
}
pub unsafe fn php_sha256_crypt(
    mut key: *const ::core::ffi::c_char,
    mut salt: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    static mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >() as *mut ::core::ffi::c_char;
    static mut buflen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut needed: ::core::ffi::c_int = (::core::mem::size_of::<
        [::core::ffi::c_char; 4],
    >() as usize)
        .wrapping_sub(1 as usize)
        .wrapping_add(::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
        .wrapping_add(9 as usize)
        .wrapping_add(1 as usize)
        .wrapping_add(strlen(salt) as ::core::ffi::c_int as usize)
        .wrapping_add(1 as usize)
        .wrapping_add(43 as usize)
        .wrapping_add(1 as usize) as ::core::ffi::c_int;
    let mut current_block_5: u64;
    if buflen < needed {
        current_block_5 = 16668937799742929182;
    } else {
        current_block_5 = 11875828834189669668;
    }
    match current_block_5 {
        16668937799742929182 => {
            let mut new_buffer: *mut ::core::ffi::c_char = realloc(
                buffer as *mut ::core::ffi::c_void,
                needed as size_t,
            ) as *mut ::core::ffi::c_char;
            let mut current_block_1: u64;
            if php_zend_type_core::ptr_is_absent(new_buffer.is_null()) {
                current_block_1 = 4988723283678924448;
            } else {
                current_block_1 = 10680521327981672866;
            }
            match current_block_1 {
                10680521327981672866 => {}
                _ => return ::core::ptr::null_mut::<::core::ffi::c_char>(),
            }
            buffer = new_buffer;
            buflen = needed;
        }
        _ => {}
    }
    return php_sha256_crypt_r(key, salt, buffer, buflen);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_CHUNK_SIZE: size_t = (2 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int) as size_t;
pub const ZEND_MM_PAGE_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int
    * 1024 as ::core::ffi::c_int;
pub const ZEND_MM_FIRST_PAGE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const ZEND_MM_MAX_LARGE_SIZE: size_t = ZEND_MM_CHUNK_SIZE
    .wrapping_sub((ZEND_MM_PAGE_SIZE * ZEND_MM_FIRST_PAGE) as size_t);
pub const ERANGE: ::core::ffi::c_int = 34 as ::core::ffi::c_int;
