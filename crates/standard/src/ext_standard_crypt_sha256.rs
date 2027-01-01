use php_zend_helpers::sys::{realloc, strlen};

pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type zend_ulong = uint64_t;
pub fn php_sha256_crypt_r(
    key: *const ::core::ffi::c_char,
    salt: *const ::core::ffi::c_char,
    buffer: *mut ::core::ffi::c_char,
    buflen: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    unsafe {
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
