pub type __int64_t = i64;
pub type int64_t = __int64_t;
pub type zend_long = int64_t;
pub const FRENCH_SDN_OFFSET: ::core::ffi::c_int = 2375474 as ::core::ffi::c_int;
pub const DAYS_PER_4_YEARS: ::core::ffi::c_int = 1461 as ::core::ffi::c_int;
pub const DAYS_PER_MONTH: ::core::ffi::c_int = 30 as ::core::ffi::c_int;
pub const FIRST_VALID: ::core::ffi::c_int = 2375840 as ::core::ffi::c_int;
pub const LAST_VALID: ::core::ffi::c_int = 2380952 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn SdnToFrench(
    mut sdn: zend_long,
    mut pYear: *mut ::core::ffi::c_int,
    mut pMonth: *mut ::core::ffi::c_int,
    mut pDay: *mut ::core::ffi::c_int,
) {
    let mut temp: zend_long = 0;
    let mut dayOfYear: ::core::ffi::c_int = 0;
    if sdn < FIRST_VALID as zend_long || sdn > LAST_VALID as zend_long {
        *pYear = 0 as ::core::ffi::c_int;
        *pMonth = 0 as ::core::ffi::c_int;
        *pDay = 0 as ::core::ffi::c_int;
        return;
    }
    temp = (sdn - FRENCH_SDN_OFFSET as zend_long) * 4 as zend_long - 1 as zend_long;
    *pYear = (temp / DAYS_PER_4_YEARS as zend_long) as ::core::ffi::c_int;
    dayOfYear = (temp % DAYS_PER_4_YEARS as zend_long / 4 as zend_long)
        as ::core::ffi::c_int;
    *pMonth = dayOfYear / DAYS_PER_MONTH + 1 as ::core::ffi::c_int;
    *pDay = dayOfYear % DAYS_PER_MONTH + 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn FrenchToSdn(
    mut year: ::core::ffi::c_int,
    mut month: ::core::ffi::c_int,
    mut day: ::core::ffi::c_int,
) -> zend_long {
    if year < 1 as ::core::ffi::c_int || year > 14 as ::core::ffi::c_int
        || month < 1 as ::core::ffi::c_int || month > 13 as ::core::ffi::c_int
        || day < 1 as ::core::ffi::c_int || day > 30 as ::core::ffi::c_int
    {
        return 0 as zend_long;
    }
    return (year * DAYS_PER_4_YEARS / 4 as ::core::ffi::c_int
        + (month - 1 as ::core::ffi::c_int) * DAYS_PER_MONTH + day + FRENCH_SDN_OFFSET)
        as zend_long;
}
#[no_mangle]
pub static mut FrenchMonthName: [*const ::core::ffi::c_char; 14] = [
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"Vendemiaire\0" as *const u8 as *const ::core::ffi::c_char,
    b"Brumaire\0" as *const u8 as *const ::core::ffi::c_char,
    b"Frimaire\0" as *const u8 as *const ::core::ffi::c_char,
    b"Nivose\0" as *const u8 as *const ::core::ffi::c_char,
    b"Pluviose\0" as *const u8 as *const ::core::ffi::c_char,
    b"Ventose\0" as *const u8 as *const ::core::ffi::c_char,
    b"Germinal\0" as *const u8 as *const ::core::ffi::c_char,
    b"Floreal\0" as *const u8 as *const ::core::ffi::c_char,
    b"Prairial\0" as *const u8 as *const ::core::ffi::c_char,
    b"Messidor\0" as *const u8 as *const ::core::ffi::c_char,
    b"Thermidor\0" as *const u8 as *const ::core::ffi::c_char,
    b"Fructidor\0" as *const u8 as *const ::core::ffi::c_char,
    b"Extra\0" as *const u8 as *const ::core::ffi::c_char,
];
