pub type __int64_t = i64;
pub type int64_t = __int64_t;
pub type zend_long = int64_t;
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
pub const ZEND_LONG_MAX: ::core::ffi::c_long = INT64_MAX;
pub const GREGOR_SDN_OFFSET: ::core::ffi::c_int = 32045 as ::core::ffi::c_int;
pub const DAYS_PER_5_MONTHS: ::core::ffi::c_int = 153 as ::core::ffi::c_int;
pub const DAYS_PER_4_YEARS: ::core::ffi::c_int = 1461 as ::core::ffi::c_int;
pub const DAYS_PER_400_YEARS: ::core::ffi::c_int = 146097 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn SdnToGregorian(
    mut sdn: zend_long,
    mut pYear: *mut ::core::ffi::c_int,
    mut pMonth: *mut ::core::ffi::c_int,
    mut pDay: *mut ::core::ffi::c_int,
) {
    let mut century: ::core::ffi::c_int = 0;
    let mut year: ::core::ffi::c_int = 0;
    let mut month: ::core::ffi::c_int = 0;
    let mut day: ::core::ffi::c_int = 0;
    let mut temp: zend_long = 0;
    let mut dayOfYear: ::core::ffi::c_int = 0;
    if !(sdn <= 0 as zend_long
        || sdn
            > (ZEND_LONG_MAX as zend_long
                - (4 as ::core::ffi::c_int * GREGOR_SDN_OFFSET) as zend_long)
                / 4 as zend_long)
    {
        temp = (sdn + GREGOR_SDN_OFFSET as zend_long) * 4 as zend_long - 1 as zend_long;
        if !(temp < 0 as zend_long
            || temp / DAYS_PER_400_YEARS as zend_long > INT_MAX as zend_long)
        {
            century = (temp / DAYS_PER_400_YEARS as zend_long) as ::core::ffi::c_int;
            temp = temp % DAYS_PER_400_YEARS as zend_long / 4 as zend_long
                * 4 as zend_long + 3 as zend_long;
            if !(century as zend_long
                > (INT_MAX / 100 as ::core::ffi::c_int) as zend_long
                    - temp / DAYS_PER_4_YEARS as zend_long)
            {
                year = ((century * 100 as ::core::ffi::c_int) as zend_long
                    + temp / DAYS_PER_4_YEARS as zend_long) as ::core::ffi::c_int;
                dayOfYear = (temp % DAYS_PER_4_YEARS as zend_long / 4 as zend_long
                    + 1 as zend_long) as ::core::ffi::c_int;
                temp = (dayOfYear * 5 as ::core::ffi::c_int - 3 as ::core::ffi::c_int)
                    as zend_long;
                month = (temp / DAYS_PER_5_MONTHS as zend_long) as ::core::ffi::c_int;
                day = (temp % DAYS_PER_5_MONTHS as zend_long / 5 as zend_long
                    + 1 as zend_long) as ::core::ffi::c_int;
                if month < 10 as ::core::ffi::c_int {
                    month += 3 as ::core::ffi::c_int;
                } else {
                    year += 1 as ::core::ffi::c_int;
                    month -= 9 as ::core::ffi::c_int;
                }
                year -= 4800 as ::core::ffi::c_int;
                if year <= 0 as ::core::ffi::c_int {
                    year -= 1;
                }
                *pYear = year;
                *pMonth = month;
                *pDay = day;
                return;
            }
        }
    }
    *pYear = 0 as ::core::ffi::c_int;
    *pMonth = 0 as ::core::ffi::c_int;
    *pDay = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn GregorianToSdn(
    mut inputYear: ::core::ffi::c_int,
    mut inputMonth: ::core::ffi::c_int,
    mut inputDay: ::core::ffi::c_int,
) -> zend_long {
    let mut year: zend_long = 0;
    let mut month: ::core::ffi::c_int = 0;
    if inputYear == 0 as ::core::ffi::c_int || inputYear < -(4714 as ::core::ffi::c_int)
        || inputYear > INT_MAX - 4800 as ::core::ffi::c_int
        || inputMonth <= 0 as ::core::ffi::c_int || inputMonth > 12 as ::core::ffi::c_int
        || inputDay <= 0 as ::core::ffi::c_int || inputDay > 31 as ::core::ffi::c_int
    {
        return 0 as zend_long;
    }
    if inputYear == -(4714 as ::core::ffi::c_int) {
        if inputMonth < 11 as ::core::ffi::c_int {
            return 0 as zend_long;
        }
        if inputMonth == 11 as ::core::ffi::c_int && inputDay < 25 as ::core::ffi::c_int
        {
            return 0 as zend_long;
        }
    }
    if inputYear < 0 as ::core::ffi::c_int {
        year = (inputYear + 4801 as ::core::ffi::c_int) as zend_long;
    } else {
        year = (inputYear + 4800 as ::core::ffi::c_int) as zend_long;
    }
    if inputMonth > 2 as ::core::ffi::c_int {
        month = inputMonth - 3 as ::core::ffi::c_int;
    } else {
        month = inputMonth + 9 as ::core::ffi::c_int;
        year -= 1;
    }
    return year / 100 as zend_long * DAYS_PER_400_YEARS as zend_long / 4 as zend_long
        + year % 100 as zend_long * DAYS_PER_4_YEARS as zend_long / 4 as zend_long
        + ((month * DAYS_PER_5_MONTHS + 2 as ::core::ffi::c_int)
            / 5 as ::core::ffi::c_int) as zend_long + inputDay as zend_long
        - GREGOR_SDN_OFFSET as zend_long;
}
#[no_mangle]
pub static mut MonthNameShort: [*const ::core::ffi::c_char; 13] = [
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"Jan\0" as *const u8 as *const ::core::ffi::c_char,
    b"Feb\0" as *const u8 as *const ::core::ffi::c_char,
    b"Mar\0" as *const u8 as *const ::core::ffi::c_char,
    b"Apr\0" as *const u8 as *const ::core::ffi::c_char,
    b"May\0" as *const u8 as *const ::core::ffi::c_char,
    b"Jun\0" as *const u8 as *const ::core::ffi::c_char,
    b"Jul\0" as *const u8 as *const ::core::ffi::c_char,
    b"Aug\0" as *const u8 as *const ::core::ffi::c_char,
    b"Sep\0" as *const u8 as *const ::core::ffi::c_char,
    b"Oct\0" as *const u8 as *const ::core::ffi::c_char,
    b"Nov\0" as *const u8 as *const ::core::ffi::c_char,
    b"Dec\0" as *const u8 as *const ::core::ffi::c_char,
];
#[no_mangle]
pub static mut MonthNameLong: [*const ::core::ffi::c_char; 13] = [
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"January\0" as *const u8 as *const ::core::ffi::c_char,
    b"February\0" as *const u8 as *const ::core::ffi::c_char,
    b"March\0" as *const u8 as *const ::core::ffi::c_char,
    b"April\0" as *const u8 as *const ::core::ffi::c_char,
    b"May\0" as *const u8 as *const ::core::ffi::c_char,
    b"June\0" as *const u8 as *const ::core::ffi::c_char,
    b"July\0" as *const u8 as *const ::core::ffi::c_char,
    b"August\0" as *const u8 as *const ::core::ffi::c_char,
    b"September\0" as *const u8 as *const ::core::ffi::c_char,
    b"October\0" as *const u8 as *const ::core::ffi::c_char,
    b"November\0" as *const u8 as *const ::core::ffi::c_char,
    b"December\0" as *const u8 as *const ::core::ffi::c_char,
];
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
