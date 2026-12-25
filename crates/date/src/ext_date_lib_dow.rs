pub type timelib_sll = ::core::ffi::c_longlong;
static mut m_table_common: [::core::ffi::c_int; 13] = [
    -(1 as ::core::ffi::c_int),
    0 as ::core::ffi::c_int,
    3 as ::core::ffi::c_int,
    3 as ::core::ffi::c_int,
    6 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    4 as ::core::ffi::c_int,
    6 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    5 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    3 as ::core::ffi::c_int,
    5 as ::core::ffi::c_int,
];
static mut m_table_leap: [::core::ffi::c_int; 13] = [
    -(1 as ::core::ffi::c_int),
    6 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    3 as ::core::ffi::c_int,
    6 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    4 as ::core::ffi::c_int,
    6 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    5 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    3 as ::core::ffi::c_int,
    5 as ::core::ffi::c_int,
];
unsafe extern "C" fn positive_mod(mut x: timelib_sll, mut y: timelib_sll) -> timelib_sll {
    let mut tmp: timelib_sll = 0;
    tmp = x % y;
    if php_zend_type_core::value_is_negative(tmp) {
        tmp += y;
    }
    return tmp;
}
unsafe extern "C" fn century_value(mut j: timelib_sll) -> timelib_sll {
    return 6 as timelib_sll - positive_mod(j, 4 as timelib_sll) * 2 as timelib_sll;
}
unsafe extern "C" fn timelib_day_of_week_ex(
    mut y: timelib_sll,
    mut m: timelib_sll,
    mut d: timelib_sll,
    mut iso: ::core::ffi::c_int,
) -> timelib_sll {
    let mut c1: timelib_sll = 0;
    let mut y1: timelib_sll = 0;
    let mut m1: timelib_sll = 0;
    let mut dow: timelib_sll = 0;
    c1 = century_value(positive_mod(y, 400 as timelib_sll) / 100 as timelib_sll);
    y1 = positive_mod(y, 100 as timelib_sll);
    m1 = (if y % 4 as timelib_sll == 0 as timelib_sll
        && (y % 100 as timelib_sll != 0 as timelib_sll
            || y % 400 as timelib_sll == 0 as timelib_sll)
    {
        m_table_leap[m as usize]
    } else {
        m_table_common[m as usize]
    }) as timelib_sll;
    dow = positive_mod(c1 + y1 + m1 + y1 / 4 as timelib_sll + d, 7 as timelib_sll);
    if php_zend_type_core::value_is_nonzero(iso) {
        if php_zend_type_core::value_is_zero(dow) {
            dow = 7 as timelib_sll;
        }
    }
    return dow;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_day_of_week(
    mut y: timelib_sll,
    mut m: timelib_sll,
    mut d: timelib_sll,
) -> timelib_sll {
    return timelib_day_of_week_ex(y, m, d, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn timelib_iso_day_of_week(
    mut y: timelib_sll,
    mut m: timelib_sll,
    mut d: timelib_sll,
) -> timelib_sll {
    return timelib_day_of_week_ex(y, m, d, 1 as ::core::ffi::c_int);
}
static mut d_table_common: [::core::ffi::c_int; 13] = [
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    59 as ::core::ffi::c_int,
    90 as ::core::ffi::c_int,
    120 as ::core::ffi::c_int,
    151 as ::core::ffi::c_int,
    181 as ::core::ffi::c_int,
    212 as ::core::ffi::c_int,
    243 as ::core::ffi::c_int,
    273 as ::core::ffi::c_int,
    304 as ::core::ffi::c_int,
    334 as ::core::ffi::c_int,
];
static mut d_table_leap: [::core::ffi::c_int; 13] = [
    0 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    60 as ::core::ffi::c_int,
    91 as ::core::ffi::c_int,
    121 as ::core::ffi::c_int,
    152 as ::core::ffi::c_int,
    182 as ::core::ffi::c_int,
    213 as ::core::ffi::c_int,
    244 as ::core::ffi::c_int,
    274 as ::core::ffi::c_int,
    305 as ::core::ffi::c_int,
    335 as ::core::ffi::c_int,
];
static mut ml_table_common: [::core::ffi::c_int; 13] = [
    0 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    28 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    30 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    30 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    30 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    30 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
];
static mut ml_table_leap: [::core::ffi::c_int; 13] = [
    0 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    29 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    30 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    30 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    30 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
    30 as ::core::ffi::c_int,
    31 as ::core::ffi::c_int,
];
#[no_mangle]
pub unsafe extern "C" fn timelib_day_of_year(
    mut y: timelib_sll,
    mut m: timelib_sll,
    mut d: timelib_sll,
) -> timelib_sll {
    return (if y % 4 as timelib_sll == 0 as timelib_sll
        && (y % 100 as timelib_sll != 0 as timelib_sll
            || y % 400 as timelib_sll == 0 as timelib_sll)
    {
        d_table_leap[m as usize]
    } else {
        d_table_common[m as usize]
    }) as timelib_sll
        + d
        - 1 as timelib_sll;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_days_in_month(
    mut y: timelib_sll,
    mut m: timelib_sll,
) -> timelib_sll {
    return (if y % 4 as timelib_sll == 0 as timelib_sll
        && (y % 100 as timelib_sll != 0 as timelib_sll
            || y % 400 as timelib_sll == 0 as timelib_sll)
    {
        ml_table_leap[m as usize]
    } else {
        ml_table_common[m as usize]
    }) as timelib_sll;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_isoweek_from_date(
    mut y: timelib_sll,
    mut m: timelib_sll,
    mut d: timelib_sll,
    mut iw: *mut timelib_sll,
    mut iy: *mut timelib_sll,
) {
    let mut y_leap: ::core::ffi::c_int = 0;
    let mut prev_y_leap: ::core::ffi::c_int = 0;
    let mut doy: ::core::ffi::c_int = 0;
    let mut jan1weekday: ::core::ffi::c_int = 0;
    let mut weekday: ::core::ffi::c_int = 0;
    y_leap = (y % 4 as timelib_sll == 0 as timelib_sll
        && (y % 100 as timelib_sll != 0 as timelib_sll
            || y % 400 as timelib_sll == 0 as timelib_sll)) as ::core::ffi::c_int;
    prev_y_leap = ((y - 1 as timelib_sll) % 4 as timelib_sll == 0 as timelib_sll
        && ((y - 1 as timelib_sll) % 100 as timelib_sll != 0 as timelib_sll
            || (y - 1 as timelib_sll) % 400 as timelib_sll == 0 as timelib_sll))
        as ::core::ffi::c_int;
    doy = (timelib_day_of_year(y, m, d) + 1 as timelib_sll) as ::core::ffi::c_int;
    if php_zend_type_core::value_is_nonzero(y_leap) && m > 2 as timelib_sll {
        doy += 1;
    }
    jan1weekday = timelib_day_of_week(y, 1 as timelib_sll, 1 as timelib_sll) as ::core::ffi::c_int;
    weekday = timelib_day_of_week(y, m, d) as ::core::ffi::c_int;
    if weekday == 0 as ::core::ffi::c_int {
        weekday = 7 as ::core::ffi::c_int;
    }
    if jan1weekday == 0 as ::core::ffi::c_int {
        jan1weekday = 7 as ::core::ffi::c_int;
    }
    if doy <= 8 as ::core::ffi::c_int - jan1weekday && jan1weekday > 4 as ::core::ffi::c_int {
        *iy = y - 1 as timelib_sll;
        if jan1weekday == 5 as ::core::ffi::c_int
            || jan1weekday == 6 as ::core::ffi::c_int && php_zend_type_core::value_is_nonzero(prev_y_leap)
        {
            *iw = 53 as timelib_sll;
        } else {
            *iw = 52 as timelib_sll;
        }
    } else {
        *iy = y;
    }
    if *iy == y {
        let mut i: ::core::ffi::c_int = 0;
        i = if php_zend_type_core::value_is_nonzero(y_leap) {
            366 as ::core::ffi::c_int
        } else {
            365 as ::core::ffi::c_int
        };
        if i - (doy - y_leap) < 4 as ::core::ffi::c_int - weekday {
            *iy = y + 1 as timelib_sll;
            *iw = 1 as timelib_sll;
            return;
        }
    }
    if *iy == y {
        let mut j: ::core::ffi::c_int = 0;
        j = doy + (7 as ::core::ffi::c_int - weekday) + (jan1weekday - 1 as ::core::ffi::c_int);
        *iw = (j / 7 as ::core::ffi::c_int) as timelib_sll;
        if jan1weekday > 4 as ::core::ffi::c_int {
            *iw -= 1 as timelib_sll;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn timelib_isodate_from_date(
    mut y: timelib_sll,
    mut m: timelib_sll,
    mut d: timelib_sll,
    mut iy: *mut timelib_sll,
    mut iw: *mut timelib_sll,
    mut id: *mut timelib_sll,
) {
    timelib_isoweek_from_date(y, m, d, iw, iy);
    *id = timelib_day_of_week_ex(y, m, d, 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn timelib_daynr_from_weeknr(
    mut iy: timelib_sll,
    mut iw: timelib_sll,
    mut id: timelib_sll,
) -> timelib_sll {
    let mut dow: timelib_sll = 0;
    let mut day: timelib_sll = 0;
    dow = timelib_day_of_week(iy, 1 as timelib_sll, 1 as timelib_sll);
    day = 0 as timelib_sll
        - (if dow > 4 as timelib_sll {
            dow - 7 as timelib_sll
        } else {
            dow
        });
    return day + (iw - 1 as timelib_sll) * 7 as timelib_sll + id;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_date_from_isodate(
    mut iy: timelib_sll,
    mut iw: timelib_sll,
    mut id: timelib_sll,
    mut y: *mut timelib_sll,
    mut m: *mut timelib_sll,
    mut d: *mut timelib_sll,
) {
    let mut daynr: timelib_sll = timelib_daynr_from_weeknr(iy, iw, id) + 1 as timelib_sll;
    let mut table: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is_leap_year: bool = false;
    *y = iy;
    is_leap_year = *y % 4 as timelib_sll == 0 as timelib_sll
        && (*y % 100 as timelib_sll != 0 as timelib_sll
            || *y % 400 as timelib_sll == 0 as timelib_sll);
    while php_zend_type_core::value_is_nonpositive(daynr) {
        *y -= 1 as timelib_sll;
        is_leap_year = *y % 4 as timelib_sll == 0 as timelib_sll
            && (*y % 100 as timelib_sll != 0 as timelib_sll
                || *y % 400 as timelib_sll == 0 as timelib_sll);
        daynr += (if php_zend_type_core::value_is_nonzero(is_leap_year as ::core::ffi::c_int) {
            366 as ::core::ffi::c_int
        } else {
            365 as ::core::ffi::c_int
        }) as timelib_sll;
    }
    while daynr
        > (if php_zend_type_core::value_is_nonzero(is_leap_year as ::core::ffi::c_int) {
            366 as ::core::ffi::c_int
        } else {
            365 as ::core::ffi::c_int
        }) as timelib_sll
    {
        daynr -= (if php_zend_type_core::value_is_nonzero(is_leap_year as ::core::ffi::c_int) {
            366 as ::core::ffi::c_int
        } else {
            365 as ::core::ffi::c_int
        }) as timelib_sll;
        *y += 1 as timelib_sll;
        is_leap_year = *y % 4 as timelib_sll == 0 as timelib_sll
            && (*y % 100 as timelib_sll != 0 as timelib_sll
                || *y % 400 as timelib_sll == 0 as timelib_sll);
    }
    table = if php_zend_type_core::value_is_nonzero(is_leap_year as ::core::ffi::c_int) {
        &raw mut ml_table_leap as *mut ::core::ffi::c_int
    } else {
        &raw mut ml_table_common as *mut ::core::ffi::c_int
    };
    *m = 1 as timelib_sll;
    while daynr > *table.offset(*m as isize) as timelib_sll {
        daynr -= *table.offset(*m as isize) as timelib_sll;
        *m += 1 as timelib_sll;
    }
    *d = daynr;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_valid_time(
    mut h: timelib_sll,
    mut i: timelib_sll,
    mut s: timelib_sll,
) -> ::core::ffi::c_int {
    if php_zend_type_core::value_is_negative(h)
        || h > 23 as timelib_sll
        || php_zend_type_core::value_is_negative(i)
        || i > 59 as timelib_sll
        || php_zend_type_core::value_is_negative(s)
        || s > 59 as timelib_sll
    {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn timelib_valid_date(
    mut y: timelib_sll,
    mut m: timelib_sll,
    mut d: timelib_sll,
) -> ::core::ffi::c_int {
    if m < 1 as timelib_sll
        || m > 12 as timelib_sll
        || d < 1 as timelib_sll
        || d > timelib_days_in_month(y, m)
    {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
