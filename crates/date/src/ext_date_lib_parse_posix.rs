use php_zend_helpers::OffsetFromExt as _;
use php_zend_core::zend_alloc::_efree;
use php_zend_core::zend_alloc::_ecalloc;
use php_zend_core::zend_alloc::_estrndup;
use crate::ext_date_lib_unixtime2tm::timelib_unixtime2gmt;


pub type size_t = usize;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type timelib_sll = ::core::ffi::c_longlong;
pub type _ttinfo = php_zend_layout::Ttinfo;
pub type ttinfo = _ttinfo;
pub type _tlinfo = php_zend_layout::Tlinfo;
pub type tlinfo = _tlinfo;
pub type _tlocinfo = php_zend_layout::Tlocinfo;
pub type tlocinfo = _tlocinfo;
pub type _timelib_posix_trans_info = php_zend_layout::TimelibPosixTransInfo<C2RustUnnamed>;
pub type C2RustUnnamed = php_zend_layout::C2rustunnamedV2<C2RustUnnamed_0>;
pub type C2RustUnnamed_0 = php_zend_layout::C2rustunnamed0V3;
pub type timelib_posix_trans_info = _timelib_posix_trans_info;
pub type _timelib_posix_str = php_zend_layout::TimelibPosixStr<timelib_sll, timelib_posix_trans_info>;
pub type timelib_posix_str = _timelib_posix_str;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _timelib_posix_transitions {
    pub count: size_t,
    pub times: [timelib_sll; 6],
    pub types: [timelib_sll; 6],
}
pub type timelib_posix_transitions = _timelib_posix_transitions;
pub type _timelib_tzinfo = php_zend_layout::TimelibTzinfo<C2RustUnnamed_2, C2RustUnnamed_1, ttinfo, tlinfo, tlocinfo, timelib_posix_str>;
pub type C2RustUnnamed_1 = php_zend_layout::C2rustunnamed1;
pub type C2RustUnnamed_2 = php_zend_layout::C2rustunnamed2;
pub type timelib_tzinfo = _timelib_tzinfo;
pub type _timelib_rel_time = php_zend_layout::TimelibRelTime<C2RustUnnamed_3, timelib_sll>;
pub type C2RustUnnamed_3 = php_zend_layout::C2rustunnamed3<timelib_sll>;
pub type timelib_rel_time = _timelib_rel_time;
pub type _timelib_time = php_zend_layout::TimelibTime<timelib_sll, timelib_tzinfo, timelib_rel_time>;
pub type timelib_time = _timelib_time;
pub const TIMELIB_POSIX_TRANS_TYPE_JULIAN_NO_FEB29: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const TIMELIB_POSIX_TRANS_TYPE_JULIAN_FEB29: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const TIMELIB_POSIX_TRANS_TYPE_MWD: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const TIMELIB_UNSET: ::core::ffi::c_int = -(9999999 as ::core::ffi::c_int);
pub const SECS_PER_DAY: ::core::ffi::c_int = 86400 as ::core::ffi::c_int;
pub const DAYS_PER_WEEK: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const DAYS_PER_YEAR: ::core::ffi::c_int = 365 as ::core::ffi::c_int;
fn read_description_numeric_abbr(
    mut ptr: *mut *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    unsafe {
    let mut begin: *const ::core::ffi::c_char = (*ptr).offset(1 as ::core::ffi::c_int as isize);
    *ptr = (*ptr).offset(1);
    while **ptr as ::core::ffi::c_int != '\0' as i32 && **ptr as ::core::ffi::c_int != '>' as i32 {
        *ptr = (*ptr).offset(1);
    }
    if **ptr as ::core::ffi::c_int == '\0' as i32 {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    if **ptr as ::core::ffi::c_int == '>' as i32 {
        *ptr = (*ptr).offset(1);
    }
    if ((*ptr).c_offset_from(begin) as ::core::ffi::c_long - 1 as ::core::ffi::c_long)
        < 1 as ::core::ffi::c_long
    {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    return _estrndup(
        begin,
        ((*ptr).c_offset_from(begin) as ::core::ffi::c_long - 1 as ::core::ffi::c_long) as size_t,
    );
    }
}
fn read_description_abbr(
    mut ptr: *mut *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    unsafe {
    let mut begin: *const ::core::ffi::c_char = *ptr;
    while **ptr as ::core::ffi::c_int >= 'A' as i32 && **ptr as ::core::ffi::c_int <= 'Z' as i32
        || **ptr as ::core::ffi::c_int >= 'a' as i32 && **ptr as ::core::ffi::c_int <= 'z' as i32
    {
        *ptr = (*ptr).offset(1);
    }
    if ((*ptr).c_offset_from(begin) as ::core::ffi::c_long) < 1 as ::core::ffi::c_long {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    return _estrndup(
        begin,
        (*ptr).c_offset_from(begin) as ::core::ffi::c_long as size_t,
    );
    }
}
fn read_description(
    mut ptr: *mut *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    unsafe {
    if **ptr as ::core::ffi::c_int == '<' as i32 {
        return read_description_numeric_abbr(ptr);
    } else {
        return read_description_abbr(ptr);
    };
    }
}
fn read_sign(mut ptr: *mut *mut ::core::ffi::c_char) -> ::core::ffi::c_int {
    unsafe {
    let mut bias: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    if **ptr as ::core::ffi::c_int == '+' as i32 {
        *ptr = (*ptr).wrapping_offset(1);
    } else if **ptr as ::core::ffi::c_int == '-' as i32 {
        bias = -(1 as ::core::ffi::c_int);
        *ptr = (*ptr).wrapping_offset(1);
    }
    return bias;
    }
}
fn read_number(mut ptr: *mut *mut ::core::ffi::c_char) -> timelib_sll {
    unsafe {
    let mut begin: *const ::core::ffi::c_char = *ptr;
    let mut acc: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while **ptr as ::core::ffi::c_int == '0' as i32 {
        *ptr = (*ptr).wrapping_offset(1);
    }
    while **ptr as ::core::ffi::c_int >= '0' as i32 && **ptr as ::core::ffi::c_int <= '9' as i32 {
        acc = acc * 10 as ::core::ffi::c_int;
        acc += **ptr as ::core::ffi::c_int - '0' as i32;
        *ptr = (*ptr).wrapping_offset(1);
    }
    if begin == *ptr as *const ::core::ffi::c_char {
        return TIMELIB_UNSET as timelib_sll;
    }
    return acc as timelib_sll;
    }
}
fn read_offset(mut ptr: *mut *mut ::core::ffi::c_char) -> timelib_sll {
    unsafe {
    let mut begin: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut bias: ::core::ffi::c_int = read_sign(ptr);
    let mut hours: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut minutes: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut seconds: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    begin = *ptr;
    hours = read_number(ptr) as ::core::ffi::c_int;
    if hours == TIMELIB_UNSET {
        return hours as timelib_sll;
    }
    if **ptr as ::core::ffi::c_int == ':' as i32 {
        *ptr = (*ptr).offset(1);
        minutes = read_number(ptr) as ::core::ffi::c_int;
        if minutes == TIMELIB_UNSET {
            return minutes as timelib_sll;
        }
    }
    if **ptr as ::core::ffi::c_int == ':' as i32 {
        *ptr = (*ptr).offset(1);
        seconds = read_number(ptr) as ::core::ffi::c_int;
        if seconds == TIMELIB_UNSET {
            return seconds as timelib_sll;
        }
    }
    if begin == *ptr as *const ::core::ffi::c_char {
        return TIMELIB_UNSET as timelib_sll;
    }
    return (-(1 as ::core::ffi::c_int)
        * bias
        * (hours * 3600 as ::core::ffi::c_int + minutes * 60 as ::core::ffi::c_int + seconds))
        as timelib_sll;
    }
}
fn read_trans_spec_mwd(
    mut ptr: *mut *mut ::core::ffi::c_char,
) -> *mut timelib_posix_trans_info {
    unsafe {
    let mut tmp: *mut timelib_posix_trans_info = timelib_posix_trans_info_ctor();
    (*tmp).type_0 = TIMELIB_POSIX_TRANS_TYPE_MWD;
    *ptr = (*ptr).offset(1);
    (*tmp).c2rust_unnamed.mwd.month = read_number(ptr) as ::core::ffi::c_int;
    if !((*tmp).c2rust_unnamed.mwd.month == TIMELIB_UNSET) {
        if !(**ptr as ::core::ffi::c_int != '.' as i32) {
            *ptr = (*ptr).offset(1);
            (*tmp).c2rust_unnamed.mwd.week = read_number(ptr) as ::core::ffi::c_int;
            if !((*tmp).c2rust_unnamed.mwd.week == TIMELIB_UNSET) {
                if !(**ptr as ::core::ffi::c_int != '.' as i32) {
                    *ptr = (*ptr).offset(1);
                    (*tmp).c2rust_unnamed.mwd.dow = read_number(ptr) as ::core::ffi::c_int;
                    if !((*tmp).c2rust_unnamed.mwd.dow == TIMELIB_UNSET) {
                        return tmp;
                    }
                }
            }
        }
    }
    timelib_posix_trans_info_dtor(tmp);
    return ::core::ptr::null_mut::<timelib_posix_trans_info>();
    }
}
fn read_transition_spec(
    mut ptr: *mut *mut ::core::ffi::c_char,
) -> *mut timelib_posix_trans_info {
    unsafe {
    let mut current_block: u64;
    let mut tmp: *mut timelib_posix_trans_info =
        ::core::ptr::null_mut::<timelib_posix_trans_info>();
    if **ptr as ::core::ffi::c_int == 'M' as i32 {
        tmp = read_trans_spec_mwd(ptr);
        if php_zend_type_core::ptr_is_absent(tmp.is_null()) {
            return ::core::ptr::null_mut::<timelib_posix_trans_info>();
        }
        current_block = 11650488183268122163;
    } else {
        tmp = timelib_posix_trans_info_ctor();
        if **ptr as ::core::ffi::c_int == 'J' as i32 {
            (*tmp).type_0 = TIMELIB_POSIX_TRANS_TYPE_JULIAN_NO_FEB29;
            *ptr = (*ptr).offset(1);
        }
        (*tmp).c2rust_unnamed.days = read_number(ptr) as ::core::ffi::c_int;
        if (*tmp).c2rust_unnamed.days == TIMELIB_UNSET {
            current_block = 17507523433732776496;
        } else {
            current_block = 11650488183268122163;
        }
    }
    match current_block {
        11650488183268122163 => {
            if **ptr as ::core::ffi::c_int == '/' as i32 {
                *ptr = (*ptr).offset(1);
                (*tmp).hour = read_offset(ptr) as ::core::ffi::c_int;
                if (*tmp).hour == TIMELIB_UNSET {
                    current_block = 17507523433732776496;
                } else {
                    (*tmp).hour = -(*tmp).hour;
                    current_block = 9606288038608642794;
                }
            } else {
                current_block = 9606288038608642794;
            }
            match current_block {
                17507523433732776496 => {}
                _ => return tmp,
            }
        }
        _ => {}
    }
    timelib_posix_trans_info_dtor(tmp);
    return ::core::ptr::null_mut::<timelib_posix_trans_info>();
    }
}
fn timelib_posix_trans_info_ctor() -> *mut timelib_posix_trans_info {
    {
    let mut tmp: *mut timelib_posix_trans_info =
        ::core::ptr::null_mut::<timelib_posix_trans_info>();
    tmp = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<timelib_posix_trans_info>() as size_t,
    ) as *mut timelib_posix_trans_info;
    php_zend_helpers::ptr_mut_c(tmp).type_0 = TIMELIB_POSIX_TRANS_TYPE_JULIAN_FEB29;
    php_zend_helpers::ptr_mut_c(tmp).hour = 2 as ::core::ffi::c_int * 3600 as ::core::ffi::c_int;
    return tmp;
    }
}
fn timelib_posix_trans_info_dtor(mut ts: *mut timelib_posix_trans_info) {
    {
    _efree(ts as *mut ::core::ffi::c_void);
    }
}
pub fn timelib_posix_str_dtor(mut ps: *mut timelib_posix_str) {
    {
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(ps).std.is_null()) {
        _efree(php_zend_helpers::ptr_mut_c(ps).std as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(ps).dst.is_null()) {
        _efree(php_zend_helpers::ptr_mut_c(ps).dst as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(ps).dst_begin.is_null()) {
        timelib_posix_trans_info_dtor(php_zend_helpers::ptr_mut_c(ps).dst_begin);
    }
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut_c(ps).dst_end.is_null()) {
        timelib_posix_trans_info_dtor(php_zend_helpers::ptr_mut_c(ps).dst_end);
    }
    _efree(ps as *mut ::core::ffi::c_void);
    }
}
pub fn timelib_parse_posix_str(
    mut posix: *const ::core::ffi::c_char,
) -> *mut timelib_posix_str {
    unsafe {
    let mut tmp: *mut timelib_posix_str = _ecalloc(
        1 as size_t,
        ::core::mem::size_of::<timelib_posix_str>() as size_t,
    ) as *mut timelib_posix_str;
    let mut ptr: *mut ::core::ffi::c_char = posix as *mut ::core::ffi::c_char;
    (*tmp).std = read_description(&raw mut ptr);
    if php_zend_type_core::ptr_is_absent((*tmp).std.is_null()) {
        timelib_posix_str_dtor(tmp);
        return ::core::ptr::null_mut::<timelib_posix_str>();
    }
    (*tmp).std_offset = read_offset(&raw mut ptr);
    if (*tmp).std_offset == TIMELIB_UNSET as timelib_sll {
        timelib_posix_str_dtor(tmp);
        return ::core::ptr::null_mut::<timelib_posix_str>();
    }
    if *ptr as ::core::ffi::c_int == '\0' as i32 {
        return tmp;
    }
    (*tmp).dst_offset = (*tmp).std_offset + 3600 as timelib_sll;
    (*tmp).dst = read_description(&raw mut ptr);
    if php_zend_type_core::ptr_is_absent((*tmp).dst.is_null()) {
        timelib_posix_str_dtor(tmp);
        return ::core::ptr::null_mut::<timelib_posix_str>();
    }
    if *ptr as ::core::ffi::c_int != ',' as i32 && *ptr as ::core::ffi::c_int != '\0' as i32 {
        (*tmp).dst_offset = read_offset(&raw mut ptr);
        if (*tmp).dst_offset == TIMELIB_UNSET as timelib_sll {
            timelib_posix_str_dtor(tmp);
            return ::core::ptr::null_mut::<timelib_posix_str>();
        }
    }
    if *ptr as ::core::ffi::c_int != ',' as i32 {
        timelib_posix_str_dtor(tmp);
        return ::core::ptr::null_mut::<timelib_posix_str>();
    }
    ptr = ptr.offset(1);
    (*tmp).dst_begin = read_transition_spec(&raw mut ptr);
    if php_zend_type_core::ptr_is_absent((*tmp).dst_begin.is_null()) {
        timelib_posix_str_dtor(tmp);
        return ::core::ptr::null_mut::<timelib_posix_str>();
    }
    if *ptr as ::core::ffi::c_int != ',' as i32 {
        timelib_posix_str_dtor(tmp);
        return ::core::ptr::null_mut::<timelib_posix_str>();
    }
    ptr = ptr.offset(1);
    (*tmp).dst_end = read_transition_spec(&raw mut ptr);
    if php_zend_type_core::ptr_is_absent((*tmp).dst_end.is_null()) {
        timelib_posix_str_dtor(tmp);
        return ::core::ptr::null_mut::<timelib_posix_str>();
    }
    if *ptr as ::core::ffi::c_int != '\0' as i32 {
        timelib_posix_str_dtor(tmp);
        return ::core::ptr::null_mut::<timelib_posix_str>();
    }
    return tmp;
    }
}
static month_lengths: [[::core::ffi::c_int; 12]; 2] = [
    [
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
    ],
    [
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
    ],
];
fn calc_transition(
    mut psi: *mut timelib_posix_trans_info,
    mut year: timelib_sll,
) -> timelib_sll {
    unsafe {
    let mut leap_year: ::core::ffi::c_int = (year % 4 as timelib_sll == 0 as timelib_sll
        && (year % 100 as timelib_sll != 0 as timelib_sll
            || year % 400 as timelib_sll == 0 as timelib_sll))
        as ::core::ffi::c_int;
    match (*psi).type_0 {
        TIMELIB_POSIX_TRANS_TYPE_JULIAN_NO_FEB29 => {
            let mut value: timelib_sll =
                ((*psi).c2rust_unnamed.days - 1 as ::core::ffi::c_int) as timelib_sll;
            if php_zend_type_core::value_is_nonzero(leap_year) && (*psi).c2rust_unnamed.days >= 60 as ::core::ffi::c_int {
                value += 1;
            }
            return value * SECS_PER_DAY as timelib_sll;
        }
        TIMELIB_POSIX_TRANS_TYPE_JULIAN_FEB29 => {
            return ((*psi).c2rust_unnamed.days * SECS_PER_DAY) as timelib_sll;
        }
        TIMELIB_POSIX_TRANS_TYPE_MWD => {
            let mut i: ::core::ffi::c_int = 0;
            let mut d: ::core::ffi::c_int = 0;
            let mut m1: ::core::ffi::c_int = 0;
            let mut yy0: ::core::ffi::c_int = 0;
            let mut yy1: ::core::ffi::c_int = 0;
            let mut yy2: ::core::ffi::c_int = 0;
            let mut dow: ::core::ffi::c_int = 0;
            let mut value_0: timelib_sll = 0 as timelib_sll;
            m1 = ((*psi).c2rust_unnamed.mwd.month + 9 as ::core::ffi::c_int)
                % 12 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int;
            yy0 = (if (*psi).c2rust_unnamed.mwd.month <= 2 as ::core::ffi::c_int {
                year - 1 as timelib_sll
            } else {
                year
            }) as ::core::ffi::c_int;
            yy1 = yy0 / 100 as ::core::ffi::c_int;
            yy2 = yy0 % 100 as ::core::ffi::c_int;
            dow = ((26 as ::core::ffi::c_int * m1 - 2 as ::core::ffi::c_int)
                / 10 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int
                + yy2
                + yy2 / 4 as ::core::ffi::c_int
                + yy1 / 4 as ::core::ffi::c_int
                - 2 as ::core::ffi::c_int * yy1)
                % 7 as ::core::ffi::c_int;
            if dow < 0 as ::core::ffi::c_int {
                dow += DAYS_PER_WEEK;
            }
            d = (*psi).c2rust_unnamed.mwd.dow - dow;
            if d < 0 as ::core::ffi::c_int {
                d += DAYS_PER_WEEK;
            }
            i = 1 as ::core::ffi::c_int;
            while i < (*psi).c2rust_unnamed.mwd.week {
                if d + DAYS_PER_WEEK
                    >= month_lengths[leap_year as usize]
                        [((*psi).c2rust_unnamed.mwd.month - 1 as ::core::ffi::c_int) as usize]
                {
                    break;
                }
                d += DAYS_PER_WEEK;
                i += 1;
            }
            value_0 = (d * SECS_PER_DAY) as timelib_sll;
            i = 0 as ::core::ffi::c_int;
            while i < (*psi).c2rust_unnamed.mwd.month - 1 as ::core::ffi::c_int {
                value_0 +=
                    (month_lengths[leap_year as usize][i as usize] * SECS_PER_DAY) as timelib_sll;
                i += 1;
            }
            return value_0;
        }
        _ => {}
    }
    return 0 as timelib_sll;
    }
}
fn count_leap_years(mut y: timelib_sll) -> timelib_sll {
    y -= 1;
    return y / 4 as timelib_sll - y / 100 as timelib_sll + y / 400 as timelib_sll;
}
pub fn timelib_ts_at_start_of_year(mut year: timelib_sll) -> timelib_sll {
    let mut epoch_leap_years: timelib_sll = count_leap_years(1970 as timelib_sll);
    let mut current_leap_years: timelib_sll = count_leap_years(year);
    return SECS_PER_DAY as timelib_sll
        * ((year - 1970 as timelib_sll) * DAYS_PER_YEAR as timelib_sll + current_leap_years
            - epoch_leap_years);
}
#[no_mangle]
pub extern "C" fn timelib_get_transitions_for_year(
    mut tz: *mut timelib_tzinfo,
    mut year: timelib_sll,
    mut transitions: *mut timelib_posix_transitions,
) {
    let mut trans_begin: timelib_sll = 0;
    let mut trans_end: timelib_sll = 0;
    let mut year_begin_ts: timelib_sll = timelib_ts_at_start_of_year(year);
    trans_begin = year_begin_ts;
    trans_begin += calc_transition(php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(tz).posix_info).dst_begin, year);
    trans_begin += php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(tz).posix_info).dst_begin).hour as timelib_sll;
    trans_begin -= php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(tz).posix_info).std_offset;
    trans_end = year_begin_ts;
    trans_end += calc_transition(php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(tz).posix_info).dst_end, year);
    trans_end += php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(tz).posix_info).dst_end).hour as timelib_sll;
    trans_end -= php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(tz).posix_info).dst_offset;
    if trans_begin < trans_end {
        php_zend_helpers::ptr_mut(transitions).times[php_zend_helpers::ptr_mut(transitions).count as usize] = trans_begin;
        php_zend_helpers::ptr_mut(transitions).times[php_zend_helpers::ptr_mut(transitions).count.wrapping_add(1 as size_t) as usize] = trans_end;
        php_zend_helpers::ptr_mut(transitions).types[php_zend_helpers::ptr_mut(transitions).count as usize] =
            php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(tz).posix_info).type_index_dst_type as timelib_sll;
        php_zend_helpers::ptr_mut(transitions).types[php_zend_helpers::ptr_mut(transitions).count.wrapping_add(1 as size_t) as usize] =
            php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(tz).posix_info).type_index_std_type as timelib_sll;
    } else {
        php_zend_helpers::ptr_mut(transitions).times[php_zend_helpers::ptr_mut(transitions).count.wrapping_add(1 as size_t) as usize] = trans_begin;
        php_zend_helpers::ptr_mut(transitions).times[php_zend_helpers::ptr_mut(transitions).count as usize] = trans_end;
        php_zend_helpers::ptr_mut(transitions).types[php_zend_helpers::ptr_mut(transitions).count.wrapping_add(1 as size_t) as usize] =
            php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(tz).posix_info).type_index_dst_type as timelib_sll;
        php_zend_helpers::ptr_mut(transitions).types[php_zend_helpers::ptr_mut(transitions).count as usize] =
            php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(tz).posix_info).type_index_std_type as timelib_sll;
    }
    php_zend_helpers::ptr_mut(transitions).count = php_zend_helpers::ptr_mut(transitions).count.wrapping_add(2 as size_t);
    }
pub fn timelib_fetch_posix_timezone_offset(
    mut tz: *mut timelib_tzinfo,
    mut ts: timelib_sll,
    mut transition_time: *mut timelib_sll,
) -> *mut ttinfo {
    unsafe {
    let mut year: timelib_sll = 0;
    let mut dummy: timelib_time = _timelib_time {
        y: 0,
        m: 0,
        d: 0,
        h: 0,
        i: 0,
        s: 0,
        us: 0,
        z: 0,
        tz_abbr: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        tz_info: ::core::ptr::null_mut::<timelib_tzinfo>(),
        dst: 0,
        relative: _timelib_rel_time {
            y: 0,
            m: 0,
            d: 0,
            h: 0,
            i: 0,
            s: 0,
            us: 0,
            weekday: 0,
            weekday_behavior: 0,
            first_last_day_of: 0,
            invert: 0,
            days: 0,
            special: C2RustUnnamed_3 {
                type_0: 0,
                amount: 0,
            },
            have_weekday_relative: 0,
            have_special_relative: 0,
        },
        sse: 0,
        have_time: 0,
        have_date: 0,
        have_zone: 0,
        have_relative: 0,
        have_weeknr_day: 0,
        sse_uptodate: 0,
        tim_uptodate: 0,
        is_localtime: 0,
        zone_type: 0,
    };
    let mut transitions: timelib_posix_transitions = _timelib_posix_transitions {
        count: 0 as size_t,
        times: [0; 6],
        types: [0; 6],
    };
    let mut i: size_t = 0;
    if (*(*tz).posix_info).dst_end.is_null() {
        if php_zend_type_core::ptr_is_present(transition_time.is_null()) {
            *transition_time = *(*tz)
                .trans
                .offset((*tz).bit64.timecnt.wrapping_sub(1 as uint64_t) as isize)
                as timelib_sll;
        }
        return (*tz)
            .type_0
            .offset((*(*tz).posix_info).type_index_std_type as isize)
            as *mut ttinfo;
    }
    timelib_unixtime2gmt(&raw mut dummy, ts);
    year = dummy.y;
    timelib_get_transitions_for_year(tz, year - 1 as timelib_sll, &raw mut transitions);
    timelib_get_transitions_for_year(tz, year, &raw mut transitions);
    timelib_get_transitions_for_year(tz, year + 1 as timelib_sll, &raw mut transitions);
    i = 1 as size_t;
    while i < transitions.count {
        if ts < transitions.times[i as usize] {
            if php_zend_type_core::ptr_is_present(transition_time.is_null()) {
                *transition_time = transitions.times[i.wrapping_sub(1 as size_t) as usize];
            }
            return (*tz).type_0.offset(
                *(&raw mut transitions.types as *mut timelib_sll)
                    .offset(i.wrapping_sub(1 as size_t) as isize) as isize,
            ) as *mut ttinfo;
        }
        i = i.wrapping_add(1);
    }
    return ::core::ptr::null_mut::<ttinfo>();
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
