extern "C" {
    fn strtoull(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulonglong;
    fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strncpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strcspn(
        __s: *const ::core::ffi::c_char,
        __reject: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_ulong;
    fn mempcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn explicit_bzero(__s: *mut ::core::ffi::c_void, __n: size_t);
    fn _emalloc(size: size_t) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _emalloc_1792() -> *mut ::core::ffi::c_void;
    fn _emalloc_80() -> *mut ::core::ffi::c_void;
    fn _emalloc_96() -> *mut ::core::ffi::c_void;
    fn _emalloc_112() -> *mut ::core::ffi::c_void;
    fn _emalloc_128() -> *mut ::core::ffi::c_void;
    fn _emalloc_160() -> *mut ::core::ffi::c_void;
    fn _emalloc_192() -> *mut ::core::ffi::c_void;
    fn _emalloc_224() -> *mut ::core::ffi::c_void;
    fn _emalloc_256() -> *mut ::core::ffi::c_void;
    fn _emalloc_320() -> *mut ::core::ffi::c_void;
    fn _emalloc_384() -> *mut ::core::ffi::c_void;
    fn _emalloc_448() -> *mut ::core::ffi::c_void;
    fn _emalloc_512() -> *mut ::core::ffi::c_void;
    fn _emalloc_640() -> *mut ::core::ffi::c_void;
    fn _emalloc_768() -> *mut ::core::ffi::c_void;
    fn _emalloc_896() -> *mut ::core::ffi::c_void;
    fn _emalloc_1024() -> *mut ::core::ffi::c_void;
    fn _emalloc_1280() -> *mut ::core::ffi::c_void;
    fn _emalloc_1536() -> *mut ::core::ffi::c_void;
    fn _emalloc_8() -> *mut ::core::ffi::c_void;
    fn _emalloc_2048() -> *mut ::core::ffi::c_void;
    fn _emalloc_2560() -> *mut ::core::ffi::c_void;
    fn _emalloc_3072() -> *mut ::core::ffi::c_void;
    fn _emalloc_16() -> *mut ::core::ffi::c_void;
    fn _emalloc_64() -> *mut ::core::ffi::c_void;
    fn _emalloc_24() -> *mut ::core::ffi::c_void;
    fn _emalloc_32() -> *mut ::core::ffi::c_void;
    fn _emalloc_40() -> *mut ::core::ffi::c_void;
    fn _emalloc_48() -> *mut ::core::ffi::c_void;
    fn _emalloc_56() -> *mut ::core::ffi::c_void;
    fn _emalloc_large(size: size_t) -> *mut ::core::ffi::c_void;
    fn _emalloc_huge(size: size_t) -> *mut ::core::ffi::c_void;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn ap_php_snprintf(
        _: *mut ::core::ffi::c_char,
        _: size_t,
        _: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type zend_ulong = uint64_t;
#[inline(always)]
unsafe extern "C" fn zend_mempcpy(
    mut dest: *mut ::core::ffi::c_void,
    mut src: *const ::core::ffi::c_void,
    mut n: size_t,
) -> *mut ::core::ffi::c_void {
    return mempcpy(dest, src, n);
}
#[no_mangle]
pub unsafe extern "C" fn __php_stpncpy(
    mut dst: *mut ::core::ffi::c_char,
    mut src: *const ::core::ffi::c_char,
    mut len: size_t,
) -> *mut ::core::ffi::c_char {
    let mut n: size_t = strlen(src);
    let mut current_block_1: u64;
    if n > len {
        current_block_1 = 792017965103506125;
    } else {
        current_block_1 = 8258075665625361029;
    }
    match current_block_1 {
        792017965103506125 => {
            n = len;
        }
        _ => {}
    }
    return strncpy(dst, src, len).offset(n as isize);
}
#[no_mangle]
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
        Some(out) if buflen > 0 && out.len() + 1 <= buflen as usize => {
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
#[no_mangle]
pub unsafe extern "C" fn php_sha256_crypt(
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
            if new_buffer.is_null() {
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
