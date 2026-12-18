pub type __int64_t = i64;
pub type int64_t = __int64_t;
pub type zend_long = int64_t;
#[no_mangle]
pub unsafe extern "C" fn DayOfWeek(mut sdn: zend_long) -> ::core::ffi::c_int {
    return (sdn % 7 as zend_long + 8 as zend_long) as ::core::ffi::c_int
        % 7 as ::core::ffi::c_int;
}
#[no_mangle]
pub static mut DayNameShort: [*const ::core::ffi::c_char; 7] = [
    b"Sun\0" as *const u8 as *const ::core::ffi::c_char,
    b"Mon\0" as *const u8 as *const ::core::ffi::c_char,
    b"Tue\0" as *const u8 as *const ::core::ffi::c_char,
    b"Wed\0" as *const u8 as *const ::core::ffi::c_char,
    b"Thu\0" as *const u8 as *const ::core::ffi::c_char,
    b"Fri\0" as *const u8 as *const ::core::ffi::c_char,
    b"Sat\0" as *const u8 as *const ::core::ffi::c_char,
];
#[no_mangle]
pub static mut DayNameLong: [*const ::core::ffi::c_char; 7] = [
    b"Sunday\0" as *const u8 as *const ::core::ffi::c_char,
    b"Monday\0" as *const u8 as *const ::core::ffi::c_char,
    b"Tuesday\0" as *const u8 as *const ::core::ffi::c_char,
    b"Wednesday\0" as *const u8 as *const ::core::ffi::c_char,
    b"Thursday\0" as *const u8 as *const ::core::ffi::c_char,
    b"Friday\0" as *const u8 as *const ::core::ffi::c_char,
    b"Saturday\0" as *const u8 as *const ::core::ffi::c_char,
];
