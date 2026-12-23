extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type __uint8_t = u8;
pub type __uint32_t = u32;
pub type size_t = usize;
pub type uint8_t = __uint8_t;
pub type uint32_t = __uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct php_crypt_extended_data {
    pub initialized: ::core::ffi::c_int,
    pub saltbits: uint32_t,
    pub old_salt: uint32_t,
    pub en_keysl: [uint32_t; 16],
    pub en_keysr: [uint32_t; 16],
    pub de_keysl: [uint32_t; 16],
    pub de_keysr: [uint32_t; 16],
    pub old_rawkey0: uint32_t,
    pub old_rawkey1: uint32_t,
    pub output: [::core::ffi::c_char; 21],
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const _PASSWORD_EFMT1: ::core::ffi::c_int = '_' as i32;
#[no_mangle]
pub unsafe extern "C" fn _crypt_extended_init() {
    // The DES tables are consts in the forbid(unsafe_code)
    // crypt_core now; nothing to initialise.
}
#[no_mangle]
pub unsafe extern "C" fn _crypt_extended_r(
    key: *const ::core::ffi::c_uchar,
    setting: *const ::core::ffi::c_char,
    data: *mut php_crypt_extended_data,
) -> *mut ::core::ffi::c_char {
    // Thin adapter: traditional/extended DES crypt lives in the
    // forbid(unsafe_code) crypt_core; here we only take the C
    // strings and write the result into data.output (21 bytes,
    // longest result 20 + NUL) as the C code did.
    let mut key_len = 0usize;
    while *key.add(key_len) != 0 {
        key_len += 1;
    }
    let mut setting_len = 0usize;
    while *setting.add(setting_len) != 0 {
        setting_len += 1;
    }
    let key = ::core::slice::from_raw_parts(key, key_len);
    let setting = ::core::slice::from_raw_parts(setting.cast::<u8>(), setting_len);
    match crate::crypt_core::des_crypt(key, setting) {
        Some(out) => {
            let output = &raw mut (*data).output as *mut u8;
            ::core::ptr::copy_nonoverlapping(out.as_ptr(), output, out.len());
            *output.add(out.len()) = 0;
            output.cast::<::core::ffi::c_char>()
        }
        None => ::core::ptr::null_mut(),
    }
}
