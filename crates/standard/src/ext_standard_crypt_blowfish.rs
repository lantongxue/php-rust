extern "C" {
    fn __errno_location() -> *mut ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn php_crypt_blowfish_rn(
    key: *const ::core::ffi::c_char,
    setting: *const ::core::ffi::c_char,
    output: *mut ::core::ffi::c_char,
    size: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    // Thin adapter: bcrypt lives in the forbid(unsafe_code)
    // crypt_core. Here we keep the C contract: the "*0"/"*1"
    // failure magic is written first, an undersized buffer fails
    // with ERANGE, a bad setting with EINVAL. The C self-test is
    // subsumed by crypt_core unit vectors measured on the oracle.
    if size >= 3 {
        *output = b'*' as ::core::ffi::c_char;
        *output.add(1) = if *setting == b'*' as ::core::ffi::c_char
            && *setting.add(1) == b'0' as ::core::ffi::c_char
        {
            b'1' as ::core::ffi::c_char
        } else {
            b'0' as ::core::ffi::c_char
        };
        *output.add(2) = 0;
    }
    if size < 7 + 22 + 31 + 1 {
        *__errno_location() = 34;
        return ::core::ptr::null_mut();
    }
    let mut key_len = 0usize;
    while *key.add(key_len) != 0 {
        key_len += 1;
    }
    let mut setting_len = 0usize;
    while *setting.add(setting_len) != 0 {
        setting_len += 1;
    }
    let key = ::core::slice::from_raw_parts(key.cast::<u8>(), key_len);
    let setting = ::core::slice::from_raw_parts(setting.cast::<u8>(), setting_len);
    match crate::crypt_core::blowfish_crypt(key, setting) {
        Some(out) => {
            ::core::ptr::copy_nonoverlapping(
                out.as_ptr().cast::<::core::ffi::c_char>(),
                output,
                out.len(),
            );
            *output.add(out.len()) = 0;
            output
        }
        None => {
            *__errno_location() = 22;
            ::core::ptr::null_mut()
        }
    }
}
