use php_calendar_algorithms::hebrew::{cycle_molad, tishri_first};
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
pub type uint64_t = __uint64_t;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
pub const HALAKIM_PER_DAY: ::core::ffi::c_int = 25920 as ::core::ffi::c_int;
pub const HALAKIM_PER_LUNAR_CYCLE: ::core::ffi::c_int = 29 as ::core::ffi::c_int
    * HALAKIM_PER_DAY + 13753 as ::core::ffi::c_int;
pub const HALAKIM_PER_METONIC_CYCLE: ::core::ffi::c_int = HALAKIM_PER_LUNAR_CYCLE
    * (12 as ::core::ffi::c_int * 19 as ::core::ffi::c_int + 7 as ::core::ffi::c_int);
pub const JEWISH_SDN_OFFSET: ::core::ffi::c_int = 347997 as ::core::ffi::c_int;
pub const JEWISH_SDN_MAX: ::core::ffi::c_long = 324542846 as ::core::ffi::c_long;
#[no_mangle]
pub static mut monthsPerYear: [::core::ffi::c_int; 19] = [
    12 as ::core::ffi::c_int,
    12 as ::core::ffi::c_int,
    13 as ::core::ffi::c_int,
    12 as ::core::ffi::c_int,
    12 as ::core::ffi::c_int,
    13 as ::core::ffi::c_int,
    12 as ::core::ffi::c_int,
    13 as ::core::ffi::c_int,
    12 as ::core::ffi::c_int,
    12 as ::core::ffi::c_int,
    13 as ::core::ffi::c_int,
    12 as ::core::ffi::c_int,
    12 as ::core::ffi::c_int,
    13 as ::core::ffi::c_int,
    12 as ::core::ffi::c_int,
    12 as ::core::ffi::c_int,
    13 as ::core::ffi::c_int,
    12 as ::core::ffi::c_int,
    13 as ::core::ffi::c_int,
];
static mut yearOffset: [::core::ffi::c_int; 19] = [
    0 as ::core::ffi::c_int,
    12 as ::core::ffi::c_int,
    24 as ::core::ffi::c_int,
    37 as ::core::ffi::c_int,
    49 as ::core::ffi::c_int,
    61 as ::core::ffi::c_int,
    74 as ::core::ffi::c_int,
    86 as ::core::ffi::c_int,
    99 as ::core::ffi::c_int,
    111 as ::core::ffi::c_int,
    123 as ::core::ffi::c_int,
    136 as ::core::ffi::c_int,
    148 as ::core::ffi::c_int,
    160 as ::core::ffi::c_int,
    173 as ::core::ffi::c_int,
    185 as ::core::ffi::c_int,
    197 as ::core::ffi::c_int,
    210 as ::core::ffi::c_int,
    222 as ::core::ffi::c_int,
];
#[no_mangle]
pub static mut JewishMonthNameLeap: [*const ::core::ffi::c_char; 14] = [
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"Tishri\0" as *const u8 as *const ::core::ffi::c_char,
    b"Heshvan\0" as *const u8 as *const ::core::ffi::c_char,
    b"Kislev\0" as *const u8 as *const ::core::ffi::c_char,
    b"Tevet\0" as *const u8 as *const ::core::ffi::c_char,
    b"Shevat\0" as *const u8 as *const ::core::ffi::c_char,
    b"Adar I\0" as *const u8 as *const ::core::ffi::c_char,
    b"Adar II\0" as *const u8 as *const ::core::ffi::c_char,
    b"Nisan\0" as *const u8 as *const ::core::ffi::c_char,
    b"Iyyar\0" as *const u8 as *const ::core::ffi::c_char,
    b"Sivan\0" as *const u8 as *const ::core::ffi::c_char,
    b"Tammuz\0" as *const u8 as *const ::core::ffi::c_char,
    b"Av\0" as *const u8 as *const ::core::ffi::c_char,
    b"Elul\0" as *const u8 as *const ::core::ffi::c_char,
];
#[no_mangle]
pub static mut JewishMonthName: [*const ::core::ffi::c_char; 14] = [
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"Tishri\0" as *const u8 as *const ::core::ffi::c_char,
    b"Heshvan\0" as *const u8 as *const ::core::ffi::c_char,
    b"Kislev\0" as *const u8 as *const ::core::ffi::c_char,
    b"Tevet\0" as *const u8 as *const ::core::ffi::c_char,
    b"Shevat\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"Adar\0" as *const u8 as *const ::core::ffi::c_char,
    b"Nisan\0" as *const u8 as *const ::core::ffi::c_char,
    b"Iyyar\0" as *const u8 as *const ::core::ffi::c_char,
    b"Sivan\0" as *const u8 as *const ::core::ffi::c_char,
    b"Tammuz\0" as *const u8 as *const ::core::ffi::c_char,
    b"Av\0" as *const u8 as *const ::core::ffi::c_char,
    b"Elul\0" as *const u8 as *const ::core::ffi::c_char,
];
#[no_mangle]
pub static mut JewishMonthHebNameLeap: [*const ::core::ffi::c_char; 14] = [
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xFA\xF9\xF8\xE9\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xE7\xF9\xE5\xEF\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xEB\xF1\xEC\xE5\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xE8\xE1\xFA\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xF9\xE1\xE8\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xE0\xE3\xF8 \xE0'\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xE0\xE3\xF8 \xE1'\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xF0\xE9\xF1\xEF\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xE0\xE9\xE9\xF8\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xF1\xE9\xE5\xEF\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xFA\xEE\xE5\xE6\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xE0\xE1\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xE0\xEC\xE5\xEC\0" as *const u8 as *const ::core::ffi::c_char,
];
#[no_mangle]
pub static mut JewishMonthHebName: [*const ::core::ffi::c_char; 14] = [
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xFA\xF9\xF8\xE9\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xE7\xF9\xE5\xEF\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xEB\xF1\xEC\xE5\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xE8\xE1\xFA\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xF9\xE1\xE8\0" as *const u8 as *const ::core::ffi::c_char,
    b"\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xE0\xE3\xF8\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xF0\xE9\xF1\xEF\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xE0\xE9\xE9\xF8\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xF1\xE9\xE5\xEF\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xFA\xEE\xE5\xE6\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xE0\xE1\0" as *const u8 as *const ::core::ffi::c_char,
    b"\xE0\xEC\xE5\xEC\0" as *const u8 as *const ::core::ffi::c_char,
];
unsafe extern "C" fn FindTishriMolad(
    mut inputDay: zend_long,
    mut pMetonicCycle: *mut ::core::ffi::c_int,
    mut pMetonicYear: *mut ::core::ffi::c_int,
    mut pMoladDay: *mut zend_long,
    mut pMoladHalakim: *mut zend_long,
) {
    let mut moladDay: zend_long = 0;
    let mut moladHalakim: zend_long = 0;
    let mut metonicCycle: ::core::ffi::c_int = 0;
    let mut metonicYear: ::core::ffi::c_int = 0;
    metonicCycle = ((inputDay + 310 as zend_long) / 6940 as zend_long)
        as ::core::ffi::c_int;
    (moladDay, moladHalakim) = u32::try_from(metonicCycle).map(cycle_molad).unwrap_or_default();
    while moladDay < inputDay - 6940 as zend_long + 310 as zend_long {
        metonicCycle += 1;
        moladHalakim += HALAKIM_PER_METONIC_CYCLE as zend_long;
        moladDay += moladHalakim / HALAKIM_PER_DAY as zend_long;
        moladHalakim = moladHalakim % HALAKIM_PER_DAY as zend_long;
    }
    metonicYear = 0 as ::core::ffi::c_int;
    while metonicYear < 18 as ::core::ffi::c_int {
        if moladDay > inputDay - 74 as zend_long {
            break;
        }
        moladHalakim
            += (HALAKIM_PER_LUNAR_CYCLE * monthsPerYear[metonicYear as usize])
                as zend_long;
        moladDay += moladHalakim / HALAKIM_PER_DAY as zend_long;
        moladHalakim = moladHalakim % HALAKIM_PER_DAY as zend_long;
        metonicYear += 1;
    }
    *pMetonicCycle = metonicCycle;
    *pMetonicYear = metonicYear;
    *pMoladDay = moladDay;
    *pMoladHalakim = moladHalakim;
}
unsafe extern "C" fn FindStartOfYear(
    mut year: ::core::ffi::c_int,
    mut pMetonicCycle: *mut ::core::ffi::c_int,
    mut pMetonicYear: *mut ::core::ffi::c_int,
    mut pMoladDay: *mut zend_long,
    mut pMoladHalakim: *mut zend_long,
    mut pTishri1: *mut ::core::ffi::c_int,
) {
    *pMetonicCycle = (year - 1 as ::core::ffi::c_int) / 19 as ::core::ffi::c_int;
    *pMetonicYear = (year - 1 as ::core::ffi::c_int) % 19 as ::core::ffi::c_int;
    (*pMoladDay, *pMoladHalakim) = u32::try_from(*pMetonicCycle).map(cycle_molad).unwrap_or_default();
    *pMoladHalakim
        += (HALAKIM_PER_LUNAR_CYCLE * yearOffset[*pMetonicYear as usize]) as zend_long;
    *pMoladDay += *pMoladHalakim / HALAKIM_PER_DAY as zend_long;
    *pMoladHalakim = *pMoladHalakim % HALAKIM_PER_DAY as zend_long;
    *pTishri1 = tishri_first(*pMetonicYear, *pMoladDay, *pMoladHalakim).unwrap_or(0) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn SdnToJewish(
    mut sdn: zend_long,
    mut pYear: *mut ::core::ffi::c_int,
    mut pMonth: *mut ::core::ffi::c_int,
    mut pDay: *mut ::core::ffi::c_int,
) {
    let mut inputDay: zend_long = 0;
    let mut day: zend_long = 0;
    let mut halakim: zend_long = 0;
    let mut metonicCycle: ::core::ffi::c_int = 0;
    let mut metonicYear: ::core::ffi::c_int = 0;
    let mut tishri1: ::core::ffi::c_int = 0;
    let mut tishri1After: ::core::ffi::c_int = 0;
    let mut yearLength: ::core::ffi::c_int = 0;
    if sdn <= JEWISH_SDN_OFFSET as zend_long || sdn > JEWISH_SDN_MAX as zend_long {
        *pYear = 0 as ::core::ffi::c_int;
        *pMonth = 0 as ::core::ffi::c_int;
        *pDay = 0 as ::core::ffi::c_int;
        return;
    }
    inputDay = sdn - JEWISH_SDN_OFFSET as zend_long;
    FindTishriMolad(
        inputDay,
        &raw mut metonicCycle,
        &raw mut metonicYear,
        &raw mut day,
        &raw mut halakim,
    );
    tishri1 = tishri_first(metonicYear, day, halakim).unwrap_or(0) as ::core::ffi::c_int;
    if inputDay >= tishri1 as zend_long {
        *pYear = metonicCycle * 19 as ::core::ffi::c_int + metonicYear
            + 1 as ::core::ffi::c_int;
        if inputDay < (tishri1 + 59 as ::core::ffi::c_int) as zend_long {
            if inputDay < (tishri1 + 30 as ::core::ffi::c_int) as zend_long {
                *pMonth = 1 as ::core::ffi::c_int;
                *pDay = (inputDay - tishri1 as zend_long + 1 as zend_long)
                    as ::core::ffi::c_int;
            } else {
                *pMonth = 2 as ::core::ffi::c_int;
                *pDay = (inputDay - tishri1 as zend_long - 29 as zend_long)
                    as ::core::ffi::c_int;
            }
            return;
        }
        halakim
            += (HALAKIM_PER_LUNAR_CYCLE * monthsPerYear[metonicYear as usize])
                as zend_long;
        day += halakim / HALAKIM_PER_DAY as zend_long;
        halakim = halakim % HALAKIM_PER_DAY as zend_long;
        tishri1After = tishri_first(
            (metonicYear + 1 as ::core::ffi::c_int) % 19 as ::core::ffi::c_int,
            day,
            halakim,
        ).unwrap_or(0) as ::core::ffi::c_int;
    } else {
        *pYear = metonicCycle * 19 as ::core::ffi::c_int + metonicYear;
        if inputDay >= (tishri1 - 177 as ::core::ffi::c_int) as zend_long {
            if inputDay > (tishri1 - 30 as ::core::ffi::c_int) as zend_long {
                *pMonth = 13 as ::core::ffi::c_int;
                *pDay = (inputDay - tishri1 as zend_long + 30 as zend_long)
                    as ::core::ffi::c_int;
            } else if inputDay > (tishri1 - 60 as ::core::ffi::c_int) as zend_long {
                *pMonth = 12 as ::core::ffi::c_int;
                *pDay = (inputDay - tishri1 as zend_long + 60 as zend_long)
                    as ::core::ffi::c_int;
            } else if inputDay > (tishri1 - 89 as ::core::ffi::c_int) as zend_long {
                *pMonth = 11 as ::core::ffi::c_int;
                *pDay = (inputDay - tishri1 as zend_long + 89 as zend_long)
                    as ::core::ffi::c_int;
            } else if inputDay > (tishri1 - 119 as ::core::ffi::c_int) as zend_long {
                *pMonth = 10 as ::core::ffi::c_int;
                *pDay = (inputDay - tishri1 as zend_long + 119 as zend_long)
                    as ::core::ffi::c_int;
            } else if inputDay > (tishri1 - 148 as ::core::ffi::c_int) as zend_long {
                *pMonth = 9 as ::core::ffi::c_int;
                *pDay = (inputDay - tishri1 as zend_long + 148 as zend_long)
                    as ::core::ffi::c_int;
            } else {
                *pMonth = 8 as ::core::ffi::c_int;
                *pDay = (inputDay - tishri1 as zend_long + 178 as zend_long)
                    as ::core::ffi::c_int;
            }
            return;
        } else {
            if monthsPerYear[((*pYear - 1 as ::core::ffi::c_int)
                % 19 as ::core::ffi::c_int) as usize] == 13 as ::core::ffi::c_int
            {
                *pMonth = 7 as ::core::ffi::c_int;
                *pDay = (inputDay - tishri1 as zend_long + 207 as zend_long)
                    as ::core::ffi::c_int;
                if *pDay > 0 as ::core::ffi::c_int {
                    return;
                }
                *pMonth -= 1;
                *pDay += 30 as ::core::ffi::c_int;
                if *pDay > 0 as ::core::ffi::c_int {
                    return;
                }
                *pMonth -= 1;
                *pDay += 30 as ::core::ffi::c_int;
            } else {
                *pMonth = 7 as ::core::ffi::c_int;
                *pDay = (inputDay - tishri1 as zend_long + 207 as zend_long)
                    as ::core::ffi::c_int;
                if *pDay > 0 as ::core::ffi::c_int {
                    return;
                }
                *pMonth -= 2 as ::core::ffi::c_int;
                *pDay += 30 as ::core::ffi::c_int;
            }
            if *pDay > 0 as ::core::ffi::c_int {
                return;
            }
            *pMonth -= 1;
            *pDay += 29 as ::core::ffi::c_int;
            if *pDay > 0 as ::core::ffi::c_int {
                return;
            }
            tishri1After = tishri1;
            FindTishriMolad(
                day - 365 as zend_long,
                &raw mut metonicCycle,
                &raw mut metonicYear,
                &raw mut day,
                &raw mut halakim,
            );
            tishri1 = tishri_first(metonicYear, day, halakim).unwrap_or(0) as ::core::ffi::c_int;
        }
    }
    yearLength = tishri1After - tishri1;
    day = inputDay - tishri1 as zend_long - 29 as zend_long;
    if yearLength == 355 as ::core::ffi::c_int || yearLength == 385 as ::core::ffi::c_int
    {
        if day <= 30 as zend_long {
            *pMonth = 2 as ::core::ffi::c_int;
            *pDay = day as ::core::ffi::c_int;
            return;
        }
        day -= 30 as zend_long;
    } else {
        if day <= 29 as zend_long {
            *pMonth = 2 as ::core::ffi::c_int;
            *pDay = day as ::core::ffi::c_int;
            return;
        }
        day -= 29 as zend_long;
    }
    *pMonth = 3 as ::core::ffi::c_int;
    *pDay = day as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn JewishToSdn(
    mut year: ::core::ffi::c_int,
    mut month: ::core::ffi::c_int,
    mut day: ::core::ffi::c_int,
) -> zend_long {
    let mut sdn: zend_long = 0;
    let mut metonicCycle: ::core::ffi::c_int = 0;
    let mut metonicYear: ::core::ffi::c_int = 0;
    let mut tishri1: ::core::ffi::c_int = 0;
    let mut tishri1After: ::core::ffi::c_int = 0;
    let mut moladDay: zend_long = 0;
    let mut moladHalakim: zend_long = 0;
    let mut yearLength: ::core::ffi::c_int = 0;
    let mut lengthOfAdarIAndII: ::core::ffi::c_int = 0;
    if year <= 0 as ::core::ffi::c_int || year >= INT_MAX - 1 as ::core::ffi::c_int
        || day <= 0 as ::core::ffi::c_int || day > 30 as ::core::ffi::c_int
    {
        return 0 as zend_long;
    }
    match month {
        1 | 2 => {
            FindStartOfYear(
                year,
                &raw mut metonicCycle,
                &raw mut metonicYear,
                &raw mut moladDay,
                &raw mut moladHalakim,
                &raw mut tishri1,
            );
            if month == 1 as ::core::ffi::c_int {
                sdn = (tishri1 + day - 1 as ::core::ffi::c_int) as zend_long;
            } else {
                sdn = (tishri1 + day + 29 as ::core::ffi::c_int) as zend_long;
            }
        }
        3 => {
            FindStartOfYear(
                year,
                &raw mut metonicCycle,
                &raw mut metonicYear,
                &raw mut moladDay,
                &raw mut moladHalakim,
                &raw mut tishri1,
            );
            moladHalakim
                += (HALAKIM_PER_LUNAR_CYCLE * monthsPerYear[metonicYear as usize])
                    as zend_long;
            moladDay += moladHalakim / HALAKIM_PER_DAY as zend_long;
            moladHalakim = moladHalakim % HALAKIM_PER_DAY as zend_long;
            tishri1After = tishri_first(
                (metonicYear + 1 as ::core::ffi::c_int) % 19 as ::core::ffi::c_int,
                moladDay,
                moladHalakim,
            ).unwrap_or(0) as ::core::ffi::c_int;
            yearLength = tishri1After - tishri1;
            if yearLength == 355 as ::core::ffi::c_int
                || yearLength == 385 as ::core::ffi::c_int
            {
                sdn = (tishri1 + day + 59 as ::core::ffi::c_int) as zend_long;
            } else {
                sdn = (tishri1 + day + 58 as ::core::ffi::c_int) as zend_long;
            }
        }
        4 | 5 | 6 => {
            FindStartOfYear(
                year + 1 as ::core::ffi::c_int,
                &raw mut metonicCycle,
                &raw mut metonicYear,
                &raw mut moladDay,
                &raw mut moladHalakim,
                &raw mut tishri1After,
            );
            if monthsPerYear[((year - 1 as ::core::ffi::c_int)
                % 19 as ::core::ffi::c_int) as usize] == 12 as ::core::ffi::c_int
            {
                lengthOfAdarIAndII = 29 as ::core::ffi::c_int;
            } else {
                lengthOfAdarIAndII = 59 as ::core::ffi::c_int;
            }
            if month == 4 as ::core::ffi::c_int {
                sdn = (tishri1After + day - lengthOfAdarIAndII
                    - 237 as ::core::ffi::c_int) as zend_long;
            } else if month == 5 as ::core::ffi::c_int {
                sdn = (tishri1After + day - lengthOfAdarIAndII
                    - 208 as ::core::ffi::c_int) as zend_long;
            } else {
                sdn = (tishri1After + day - lengthOfAdarIAndII
                    - 178 as ::core::ffi::c_int) as zend_long;
            }
        }
        _ => {
            FindStartOfYear(
                year + 1 as ::core::ffi::c_int,
                &raw mut metonicCycle,
                &raw mut metonicYear,
                &raw mut moladDay,
                &raw mut moladHalakim,
                &raw mut tishri1After,
            );
            match month {
                7 => {
                    sdn = (tishri1After + day - 207 as ::core::ffi::c_int) as zend_long;
                }
                8 => {
                    sdn = (tishri1After + day - 178 as ::core::ffi::c_int) as zend_long;
                }
                9 => {
                    sdn = (tishri1After + day - 148 as ::core::ffi::c_int) as zend_long;
                }
                10 => {
                    sdn = (tishri1After + day - 119 as ::core::ffi::c_int) as zend_long;
                }
                11 => {
                    sdn = (tishri1After + day - 89 as ::core::ffi::c_int) as zend_long;
                }
                12 => {
                    sdn = (tishri1After + day - 60 as ::core::ffi::c_int) as zend_long;
                }
                13 => {
                    sdn = (tishri1After + day - 30 as ::core::ffi::c_int) as zend_long;
                }
                _ => return 0 as zend_long,
            }
        }
    }
    return sdn + JEWISH_SDN_OFFSET as zend_long;
}
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
