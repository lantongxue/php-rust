pub type wchar_t = i32;
pub unsafe extern "C" fn uriBaseRuntimeVersionA() -> *const ::core::ffi::c_char {
    return b"1.0.3\0" as *const u8 as *const ::core::ffi::c_char;
}
pub unsafe extern "C" fn uriBaseRuntimeVersionW() -> *const wchar_t {
    return (b"1\0\0\0.\0\0\x000\0\0\0.\0\0\x003\0\0\0\0\0\0\0" as *const u8 as *const [u8; 24]) as *const wchar_t;
}
