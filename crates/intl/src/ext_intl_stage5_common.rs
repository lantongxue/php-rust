pub use crate::ext_intl_intl_error::IntlException_ce_ptr;
// Round 522 stage 5: shared plumbing for IntlDateFormatter +
// IntlCalendar/IntlGregorianCalendar + IntlTimeZone +
// IntlIterator hand translations. Upstream dateformat/*.c is C
// binding ICU udat_*; calendar/*.cpp, timezone/*.cpp,
// common/common_enum.cpp and common/common_date.cpp are C++
// binding ICU Calendar/TimeZone/StringEnumeration -- translated
// to Rust binding the ICU 74 C API (ucal_*/udat_*/uenum_*);
// ext/intl C/C++ never compiled/linked as-is.
//
// Object layouts match upstream:
// - TimeZone_object { intl_error err; const TimeZone *utimezone;
//   bool should_delete; zend_object zo; } zo@32, size 88. Our
//   utimezone slot holds a boxed Rust String (the zone ID as
//   ICU TimeZone::createTimeZone would normalize it, measured
//   via ucal_open + ucal_getTimeZoneID).
// - Calendar_object { intl_error err; Calendar *ucal;
//   zend_object zo; } zo@24, size 80 (intl_object_layout); the
//   handle is a real UCalendar*.
// - IntlDateFormatter_object { dateformat_data { err; UDateFormat
//   *udatf; } int date_type; int time_type; int calendar;
//   char *requested_locale; zend_object zo; } zo@48, size 104.
// - IntlIterator_object { intl_error err;
//   zend_object_iterator *iterator; zend_object zo; } zo@24.

pub use php_zend_core::zend_interfaces::zend_ce_iterator;
use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;
use crate::ext_intl_stage4_common::*;

pub const MAY_BE_ANY: u32 = MAY_BE_NULL
    | MAY_BE_FALSE
    | MAY_BE_TRUE
    | MAY_BE_LONG
    | MAY_BE_DOUBLE
    | MAY_BE_STRING
    | MAY_BE_ARRAY
    | MAY_BE_OBJECT
    | (1 << 9); // MAY_BE_RESOURCE
pub const MAY_BE_VOID: u32 = 1 << 14;
pub const MAY_BE_STATIC: u32 = 1 << 15;

pub const ZEND_ACC_ABSTRACT: u32 = 1 << 6;

pub const U_MEMORY_ALLOCATION_ERROR: UErrorCode = 7;
pub const U_INTERNAL_PROGRAM_ERROR: UErrorCode = 5;
pub const U_UNSUPPORTED_ERROR: UErrorCode = 16;

#[repr(C)]
pub struct UCalendar {
    _private: [u8; 0],
}
#[repr(C)]
pub struct UDateFormat {
    _private: [u8; 0],
}
pub type UEnumeration = php_zend_layout::Uenumeration;

unsafe extern "C" {
    pub safe fn php_date_get_timezone_ce() -> *mut zend_class_entry;
    pub safe fn php_date_get_date_ce() -> *mut zend_class_entry;
    pub safe fn php_date_get_interface_ce() -> *mut zend_class_entry;
    #[link_name = "ucal_open_74"]
    pub fn ucal_open(
        zone_id: *const u16,
        len: i32,
        locale: *const ::core::ffi::c_char,
        type_: i32,
        status: *mut UErrorCode,
    ) -> *mut UCalendar;
    #[link_name = "ucal_close_74"]
    pub fn ucal_close(cal: *mut UCalendar);
    #[link_name = "ucal_clone_74"]
    pub fn ucal_clone(cal: *const UCalendar, status: *mut UErrorCode) -> *mut UCalendar;
    #[link_name = "ucal_getTimeZoneID_74"]
    pub fn ucal_getTimeZoneID(
        cal: *const UCalendar,
        result: *mut u16,
        capacity: i32,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "ucal_setTimeZone_74"]
    pub fn ucal_setTimeZone(
        cal: *mut UCalendar,
        zone_id: *const u16,
        len: i32,
        status: *mut UErrorCode,
    );
    #[link_name = "ucal_getNow_74"]
    pub fn ucal_getNow() -> f64;
    #[link_name = "ucal_getMillis_74"]
    pub fn ucal_getMillis(cal: *const UCalendar, status: *mut UErrorCode) -> f64;
    #[link_name = "ucal_setMillis_74"]
    pub fn ucal_setMillis(cal: *mut UCalendar, millis: f64, status: *mut UErrorCode);
    #[link_name = "ucal_get_74"]
    pub fn ucal_get(cal: *const UCalendar, field: i32, status: *mut UErrorCode) -> i32;
    #[link_name = "ucal_set_74"]
    pub fn ucal_set(cal: *mut UCalendar, field: i32, value: i32);
    #[link_name = "ucal_add_74"]
    pub fn ucal_add(cal: *mut UCalendar, field: i32, amount: i32, status: *mut UErrorCode);
    #[link_name = "ucal_roll_74"]
    pub fn ucal_roll(cal: *mut UCalendar, field: i32, amount: i32, status: *mut UErrorCode);
    #[link_name = "ucal_clear_74"]
    pub fn ucal_clear(cal: *mut UCalendar);
    #[link_name = "ucal_clearField_74"]
    pub fn ucal_clearField(cal: *mut UCalendar, field: i32);
    #[link_name = "ucal_isSet_74"]
    pub fn ucal_isSet(cal: *const UCalendar, field: i32) -> i8;
    #[link_name = "ucal_setDate_74"]
    pub fn ucal_setDate(
        cal: *mut UCalendar,
        year: i32,
        month: i32,
        date: i32,
        status: *mut UErrorCode,
    );
    #[link_name = "ucal_setDateTime_74"]
    pub fn ucal_setDateTime(
        cal: *mut UCalendar,
        year: i32,
        month: i32,
        date: i32,
        hour: i32,
        minute: i32,
        second: i32,
        status: *mut UErrorCode,
    );
    #[link_name = "ucal_getLimit_74"]
    pub fn ucal_getLimit(
        cal: *const UCalendar,
        field: i32,
        type_: i32,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "ucal_getAttribute_74"]
    pub fn ucal_getAttribute(cal: *const UCalendar, attr: i32) -> i32;
    #[link_name = "ucal_setAttribute_74"]
    pub fn ucal_setAttribute(cal: *mut UCalendar, attr: i32, value: i32);
    #[link_name = "ucal_getLocaleByType_74"]
    pub fn ucal_getLocaleByType(
        cal: *const UCalendar,
        type_: i32,
        status: *mut UErrorCode,
    ) -> *const ::core::ffi::c_char;
    #[link_name = "ucal_getType_74"]
    pub fn ucal_getType(cal: *const UCalendar, status: *mut UErrorCode)
        -> *const ::core::ffi::c_char;
    #[link_name = "ucal_getDayOfWeekType_74"]
    pub fn ucal_getDayOfWeekType(
        cal: *const UCalendar,
        day_of_week: i32,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "ucal_getWeekendTransition_74"]
    pub fn ucal_getWeekendTransition(
        cal: *const UCalendar,
        day_of_week: i32,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "ucal_isWeekend_74"]
    pub fn ucal_isWeekend(cal: *const UCalendar, millis: f64, status: *mut UErrorCode) -> i8;
    #[link_name = "ucal_inDaylightTime_74"]
    pub fn ucal_inDaylightTime(cal: *const UCalendar, status: *mut UErrorCode) -> i8;
    #[link_name = "ucal_equivalentTo_74"]
    pub fn ucal_equivalentTo(cal1: *const UCalendar, cal2: *const UCalendar) -> i8;
    #[link_name = "ucal_getFieldDifference_74"]
    pub fn ucal_getFieldDifference(
        cal: *mut UCalendar,
        millis: f64,
        field: i32,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "ucal_getGregorianChange_74"]
    pub fn ucal_getGregorianChange(cal: *const UCalendar, status: *mut UErrorCode) -> f64;
    #[link_name = "ucal_setGregorianChange_74"]
    pub fn ucal_setGregorianChange(cal: *mut UCalendar, millis: f64, status: *mut UErrorCode);
    #[link_name = "ucal_countAvailable_74"]
    pub fn ucal_countAvailable() -> i32;
    #[link_name = "ucal_getAvailable_74"]
    pub fn ucal_getAvailable(index: i32) -> *const ::core::ffi::c_char;
    #[link_name = "ucal_getKeywordValuesForLocale_74"]
    pub fn ucal_getKeywordValuesForLocale(
        key: *const ::core::ffi::c_char,
        locale: *const ::core::ffi::c_char,
        commonly_used: i8,
        status: *mut UErrorCode,
    ) -> *mut UEnumeration;
    #[link_name = "ucal_openTimeZones_74"]
    pub fn ucal_openTimeZones(status: *mut UErrorCode) -> *mut UEnumeration;
    #[link_name = "ucal_openCountryTimeZones_74"]
    pub fn ucal_openCountryTimeZones(
        country: *const ::core::ffi::c_char,
        status: *mut UErrorCode,
    ) -> *mut UEnumeration;
    #[link_name = "ucal_openTimeZoneIDEnumeration_74"]
    pub fn ucal_openTimeZoneIDEnumeration(
        zone_type: i32,
        region: *const ::core::ffi::c_char,
        raw_offset: *const i32,
        status: *mut UErrorCode,
    ) -> *mut UEnumeration;
    #[link_name = "ucal_getCanonicalTimeZoneID_74"]
    pub fn ucal_getCanonicalTimeZoneID(
        id: *const u16,
        len: i32,
        result: *mut u16,
        capacity: i32,
        is_system_id: *mut i8,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "ucal_getIanaTimeZoneID_74"]
    pub fn ucal_getIanaTimeZoneID(
        id: *const u16,
        len: i32,
        result: *mut u16,
        capacity: i32,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "ucal_getWindowsTimeZoneID_74"]
    pub fn ucal_getWindowsTimeZoneID(
        id: *const u16,
        len: i32,
        result: *mut u16,
        capacity: i32,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "ucal_getTimeZoneIDForWindowsID_74"]
    pub fn ucal_getTimeZoneIDForWindowsID(
        win_id: *const u16,
        len: i32,
        region: *const ::core::ffi::c_char,
        result: *mut u16,
        capacity: i32,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "ucal_getDSTSavings_74"]
    pub fn ucal_getDSTSavings(zone_id: *const u16, status: *mut UErrorCode) -> i32;
    #[link_name = "ucal_getTZDataVersion_74"]
    pub fn ucal_getTZDataVersion(status: *mut UErrorCode) -> *const ::core::ffi::c_char;
    #[link_name = "ucal_getDefaultTimeZone_74"]
    pub fn ucal_getDefaultTimeZone(
        result: *mut u16,
        capacity: i32,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "ucal_getTimeZoneDisplayName_74"]
    pub fn ucal_getTimeZoneDisplayName(
        cal: *const UCalendar,
        type_: i32,
        locale: *const ::core::ffi::c_char,
        result: *mut u16,
        capacity: i32,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "ucal_getTimeZoneOffsetFromLocal_74"]
    pub fn ucal_getTimeZoneOffsetFromLocal(
        cal: *const UCalendar,
        non_existing_opt: i32,
        duplicated_opt: i32,
        raw_offset: *mut i32,
        dst_offset: *mut i32,
        status: *mut UErrorCode,
    );
    #[link_name = "uenum_next_74"]
    pub fn uenum_next(
        en: *mut UEnumeration,
        result_length: *mut i32,
        status: *mut UErrorCode,
    ) -> *const ::core::ffi::c_char;
    #[link_name = "uenum_close_74"]
    pub fn uenum_close(en: *mut UEnumeration);
    #[link_name = "uloc_getISOCountries_74"]
    pub fn uloc_getISOCountries() -> *const *const ::core::ffi::c_char;

    #[link_name = "udat_open_74"]
    pub fn udat_open(
        time_style: i32,
        date_style: i32,
        locale: *const ::core::ffi::c_char,
        tz_id: *const u16,
        tz_id_len: i32,
        pattern: *const u16,
        pattern_len: i32,
        status: *mut UErrorCode,
    ) -> *mut UDateFormat;
    #[link_name = "udat_close_74"]
    pub fn udat_close(fmt: *mut UDateFormat);
    #[link_name = "udat_clone_74"]
    pub fn udat_clone(fmt: *const UDateFormat, status: *mut UErrorCode) -> *mut UDateFormat;
    #[link_name = "udat_format_74"]
    pub fn udat_format(
        fmt: *const UDateFormat,
        millis: f64,
        result: *mut u16,
        capacity: i32,
        field_position: *mut ::core::ffi::c_void,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "udat_parse_74"]
    pub fn udat_parse(
        fmt: *const UDateFormat,
        text: *const u16,
        text_len: i32,
        parse_pos: *mut i32,
        status: *mut UErrorCode,
    ) -> f64;
    #[link_name = "udat_parseCalendar_74"]
    pub fn udat_parseCalendar(
        fmt: *const UDateFormat,
        cal: *mut UCalendar,
        text: *const u16,
        text_len: i32,
        parse_pos: *mut i32,
        status: *mut UErrorCode,
    );
    #[link_name = "udat_getCalendar_74"]
    pub fn udat_getCalendar(fmt: *const UDateFormat) -> *const UCalendar;
    #[link_name = "udat_setCalendar_74"]
    pub fn udat_setCalendar(fmt: *mut UDateFormat, cal: *const UCalendar);
    #[link_name = "udat_applyPattern_74"]
    pub fn udat_applyPattern(
        fmt: *mut UDateFormat,
        localized: i8,
        pattern: *const u16,
        pattern_len: i32,
    );
    #[link_name = "udat_toPattern_74"]
    pub fn udat_toPattern(
        fmt: *const UDateFormat,
        localized: i8,
        result: *mut u16,
        capacity: i32,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "udat_getLocaleByType_74"]
    pub fn udat_getLocaleByType(
        fmt: *const UDateFormat,
        type_: i32,
        status: *mut UErrorCode,
    ) -> *const ::core::ffi::c_char;
    #[link_name = "udat_isLenient_74"]
    pub fn udat_isLenient(fmt: *const UDateFormat) -> i8;
    #[link_name = "udat_setLenient_74"]
    pub fn udat_setLenient(fmt: *mut UDateFormat, lenient: i8);

    pub safe fn instanceof_function_slow(
        instance_ce: *mut zend_class_entry,
        ce: *mut zend_class_entry,
    ) -> bool;
    pub safe fn get_timezone_info() -> *mut ::core::ffi::c_void; // timelib_tzinfo*, name@0
    pub safe fn zend_call_known_function(
        fn_: *mut ::core::ffi::c_void,
        object: *mut ::core::ffi::c_void,
        called_scope: *mut zend_class_entry,
        retval: *mut zval,
        param_count: u32,
        params: *mut zval,
        named_params: *mut ::core::ffi::c_void,
    );
    pub safe fn get_active_function_or_method_name() -> *mut zend_string;
    pub safe fn zend_throw_error_exception(
        ce: *mut zend_class_entry,
        message: *mut zend_string,
        code: i64,
        options: i32,
    ) -> *mut ::core::ffi::c_void;
    pub fn zend_argument_error(
        ce: *mut zend_class_entry,
        arg_num: u32,
        format: *const ::core::ffi::c_char,
        ...
    );
    pub fn zend_argument_count_error(format: *const ::core::ffi::c_char, ...);
    pub safe fn zend_get_parameters_array_ex(num_args: u32, args: *mut zval) -> i32;
    pub safe fn object_init_with_constructor(
        zv: *mut zval,
        ce: *mut zend_class_entry,
        param_count: u32,
        params: *mut zval,
        named_params: *mut ::core::ffi::c_void,
    ) -> i32;
    pub safe fn _is_numeric_string_ex(
        str_: *const ::core::ffi::c_char,
        length: usize,
        lval: *mut i64,
        dval: *mut f64,
        allow_errors: bool,
        oflow_info: *mut i32,
        trailing_data: *mut bool,
    ) -> u8;
    pub safe fn zend_try_assign_typed_ref_bool(
        ref_: *mut zend_reference,
        value: bool,
    ) -> i32;
    pub safe fn _try_convert_to_string(zv: *mut zval) -> bool;
    pub safe fn zend_zval_value_name(zv: *mut zval) -> *const ::core::ffi::c_char;
    pub safe fn zend_hash_str_update(
        ht: *mut zend_array,
        key: *const ::core::ffi::c_char,
        len: usize,
        data: *mut zval,
    ) -> *mut zval;
    pub safe fn zend_hash_copy(
        target: *mut zend_array,
        source: *const zend_array,
        copy_ctor: php_zend_layout::OptRustFn1<*mut zval, ()>,
    );
    pub safe fn zend_hash_destroy(ht: *mut zend_array);
    pub safe fn zval_add_ref(zv: *mut zval);
    pub safe fn zend_iterator_init(iter: *mut ::core::ffi::c_void);
}

// ---- UTF-16 helpers ----

pub fn utf8_to_utf16(s: &[u8]) -> Option<Vec<u16>> {
    unsafe {
    let mut ustr: *mut u16 = ::core::ptr::null_mut();
    let mut ulen: i32 = 0;
    let mut status: UErrorCode = U_ZERO_ERROR;
    intl_convert_utf8_to_utf16(
        &raw mut ustr,
        &raw mut ulen,
        s.as_ptr() as *const ::core::ffi::c_char,
        s.len(),
        &raw mut status,
    );
    if php_zend_type_core::value_is_positive(status) {
        if php_zend_type_core::ptr_is_present(ustr.is_null()) {
            _efree(ustr as *mut ::core::ffi::c_void);
        }
        return None;
    }
    let v = ::core::slice::from_raw_parts(ustr, ulen as usize).to_vec();
    _efree(ustr as *mut ::core::ffi::c_void);
    Some(v)
    }
}

/// intl_stringFromChar equivalent status: FAILURE on invalid UTF-8.
pub fn utf8_to_utf16_status(s: &[u8], status: *mut UErrorCode) -> Option<Vec<u16>> {
    unsafe {
    let mut ustr: *mut u16 = ::core::ptr::null_mut();
    let mut ulen: i32 = 0;
    intl_convert_utf8_to_utf16(
        &raw mut ustr,
        &raw mut ulen,
        s.as_ptr() as *const ::core::ffi::c_char,
        s.len(),
        status,
    );
    if *status > 0 {
        if php_zend_type_core::ptr_is_present(ustr.is_null()) {
            _efree(ustr as *mut ::core::ffi::c_void);
        }
        return None;
    }
    let v = ::core::slice::from_raw_parts(ustr, ulen as usize).to_vec();
    _efree(ustr as *mut ::core::ffi::c_void);
    Some(v)
    }
}

pub fn utf16_to_string(u: &[u16]) -> String {
    String::from_utf16_lossy(u)
}

/// Call an ICU function filling a UChar buffer, growing as needed.
/// f(buf, capacity, status) -> needed length.
pub fn icu_utf16_call<F: FnMut(*mut u16, i32, *mut UErrorCode) -> i32>(
    mut f: F,
    status: *mut UErrorCode,
) -> Vec<u16> {
    unsafe {
    let mut cap: i32 = 128;
    loop {
        let mut buf = vec![0u16; cap as usize];
        *status = U_ZERO_ERROR;
        let n = f(buf.as_mut_ptr(), cap, status);
        if *status == U_BUFFER_OVERFLOW_ERROR && n > cap {
            cap = n + 1;
            continue;
        }
        if php_zend_type_core::value_is_negative(n) {
            return Vec::new();
        }
        buf.truncate(n.min(cap) as usize);
        return buf;
    }
    }
}

pub fn retval_utf16(rv: *mut zval, u: &[u16], err: *mut intl_error_layout) -> bool {
    unsafe {
    // INTL_METHOD_RETVAL_UTF8 equivalent; err is object error at
    // offset 0 of the object layout.
    let u8str = intl_convert_utf16_to_utf8(u.as_ptr(), u.len() as i32, &raw mut (*err).code);
    let intern = err as *mut intl_object_layout;
    if check_status(intern, b"Error converting value to UTF-8\0", rv) {
        return false;
    }
    retval_str(rv, u8str);
    true
    }
}

// ---- time zone ID handling (ICU TimeZone semantics via ucal) ----

/// TimeZone::createTimeZone(id)->getID(): normalized ID, or
/// "Etc/Unknown" when ICU does not understand the ID.
pub fn tz_create_id(id: &str) -> String {
    unsafe {
    let Some(u) = utf8_to_utf16(id.as_bytes()) else {
        return "Etc/Unknown".to_string();
    };
    let mut status: UErrorCode = U_ZERO_ERROR;
    let cal = ucal_open(
        u.as_ptr(),
        u.len() as i32,
        b"en_US\0".as_ptr() as *const ::core::ffi::c_char,
        0,
        &raw mut status,
    );
    if php_zend_type_core::ptr_is_absent(cal.is_null()) {
        return "Etc/Unknown".to_string();
    }
    let mut st2: UErrorCode = U_ZERO_ERROR;
    let out = icu_utf16_call(
        |buf, cap, st| ucal_getTimeZoneID(cal, buf, cap, st),
        &raw mut st2,
    );
    ucal_close(cal);
    utf16_to_string(&out)
    }
}

pub fn tz_canonical_id(id: &str) -> (Option<String>, bool, UErrorCode) {
    unsafe {
    let mut status: UErrorCode = U_ZERO_ERROR;
    let Some(u) = utf8_to_utf16_status(id.as_bytes(), &raw mut status) else {
        return (None, false, status);
    };
    let mut is_system: i8 = 0;
    let out = icu_utf16_call(
        |buf, cap, st| {
            ucal_getCanonicalTimeZoneID(u.as_ptr(), u.len() as i32, buf, cap, &raw mut is_system, st)
        },
        &raw mut status,
    );
    if php_zend_type_core::value_is_positive(status) {
        return (None, php_zend_type_core::value_is_nonzero(is_system), status);
    }
    (Some(utf16_to_string(&out)), php_zend_type_core::value_is_nonzero(is_system), status)
    }
}

/// Open a calendar for a zone ID (already normalized or raw).
pub fn open_cal_for_zone(id: &str, locale: *const ::core::ffi::c_char) -> *mut UCalendar {
    unsafe {
    let u = utf8_to_utf16(id.as_bytes()).unwrap_or_default();
    let mut status: UErrorCode = U_ZERO_ERROR;
    ucal_open(u.as_ptr(), u.len() as i32, locale, 0, &raw mut status)
    }
}

/// Raw offset (ms) of a zone at the current time: the
/// UCAL_ZONE_OFFSET field. Matches TimeZone::getRawOffset for
/// system and custom zones.
pub fn tz_raw_offset(id: &str) -> i32 {
    unsafe {
    let cal = open_cal_for_zone(id, b"en_US\0".as_ptr() as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(cal.is_null()) {
        return 0;
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    let v = ucal_get(cal, 15, &raw mut status); // UCAL_ZONE_OFFSET
    ucal_close(cal);
    v
    }
}

pub fn tz_dst_savings(id: &str) -> i32 {
    unsafe {
    let u = utf8_to_utf16(id.as_bytes()).unwrap_or_default();
    let mut status: UErrorCode = U_ZERO_ERROR;
    // ucal_getDSTSavings takes a NUL-terminated zone ID.
    let mut z = u.clone();
    z.push(0);
    ucal_getDSTSavings(z.as_ptr(), &raw mut status)
    }
}

/// TimeZone::useDaylightTime: measured equivalent to
/// getDSTSavings() != 0 on ICU 74 zones (Tokyo/Fiji historical
/// DST gives savings 0 and useDaylightTime false).
pub fn tz_use_daylight(id: &str) -> bool {
    unsafe {
    tz_dst_savings(id) != 0
    }
}

/// (raw, dst) offsets at a UTC instant (local=false) or at a
/// local wall time (local=true; ICU resolves nonexistent and
/// duplicated wall times to the later offset, measured).
pub fn tz_get_offset(id: &str, millis: f64, local: bool) -> (i32, i32, UErrorCode) {
    unsafe {
    let cal = open_cal_for_zone(id, b"en_US\0".as_ptr() as *const ::core::ffi::c_char);
    if php_zend_type_core::ptr_is_absent(cal.is_null()) {
        return (0, 0, U_ILLEGAL_ARGUMENT_ERROR);
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    if local {
        // Set the calendar to the wall time as if UTC, then ask
        // for the offset from local. Options: UCAL_TZ_LOCAL_LATTER
        // for both (measured against oracle at transitions).
        let utc = open_cal_for_zone("GMT", b"en_US\0".as_ptr() as *const ::core::ffi::c_char);
        ucal_setMillis(utc, millis, &raw mut status);
        let fields = [1, 2, 5, 11, 12, 13, 14]; // YEAR MONTH DATE HOUR_OF_DAY MINUTE SECOND MILLISECOND
        for f in fields {
            let v = ucal_get(utc, f, &raw mut status);
            ucal_set(cal, f, v);
        }
        ucal_close(utc);
        let mut raw: i32 = 0;
        let mut dst: i32 = 0;
        // UCAL_TZ_LOCAL_LATTER (0x0C) for both options matches
        // oracle at nonexistent/duplicated wall times.
        ucal_getTimeZoneOffsetFromLocal(cal, 0x0C, 0x0C, &raw mut raw, &raw mut dst, &raw mut status);
        ucal_close(cal);
        (raw, dst, status)
    } else {
        ucal_setMillis(cal, millis, &raw mut status);
        let raw = ucal_get(cal, 15, &raw mut status);
        let dst = ucal_get(cal, 16, &raw mut status);
        ucal_close(cal);
        (raw, dst, status)
    }
    }
}

pub fn enum_to_vec(en: *mut UEnumeration) -> Vec<String> {
    unsafe {
    let mut out = Vec::new();
    if php_zend_type_core::ptr_is_absent(en.is_null()) {
        return out;
    }
    loop {
        let mut len: i32 = 0;
        let mut status: UErrorCode = U_ZERO_ERROR;
        let p = uenum_next(en, &raw mut len, &raw mut status);
        if php_zend_type_core::ptr_is_absent(p.is_null()) || php_zend_type_core::value_is_positive(status) {
            break;
        }
        let bytes = ::core::slice::from_raw_parts(p as *const u8, len as usize);
        out.push(String::from_utf8_lossy(bytes).into_owned());
    }
    uenum_close(en);
    out
    }
}

/// Equivalent IDs: system IDs sharing the same canonical ID, in
/// ucal_openTimeZones enumeration order (measured identical to
/// TimeZone::countEquivalentIDs/getEquivalentID).
pub fn tz_equivalent_ids(id: &str) -> Vec<String> {
    unsafe {
    let (canon, _, status) = tz_canonical_id(id);
    let Some(canon) = canon else {
        return Vec::new();
    };
    if php_zend_type_core::value_is_positive(status) {
        return Vec::new();
    }
    let mut st: UErrorCode = U_ZERO_ERROR;
    let all = enum_to_vec(ucal_openTimeZones(&raw mut st));
    let mut out = Vec::new();
    for zid in all {
        let (c, _, _) = tz_canonical_id(&zid);
        if c.as_deref() == Some(canon.as_str()) {
            out.push(zid);
        }
    }
    out
    }
}

/// TimeZone::getRegion: country from country zone enumerations;
/// "001" for system IDs with no country; None for non-system.
pub fn tz_region(id: &str) -> Option<String> {
    unsafe {
    let (canon, is_system, status) = tz_canonical_id(id);
    if canon.is_none() || php_zend_type_core::value_is_positive(status) || !is_system {
        return None;
    }
    use std::sync::OnceLock;
    static MAP: OnceLock<std::collections::HashMap<String, String>> = OnceLock::new();
    let map = MAP.get_or_init(|| {
        let mut m = std::collections::HashMap::new();
        {
            let countries = uloc_getISOCountries();
            let mut i = 0;
            while !(*countries.add(i)).is_null() {
                let c = *countries.add(i);
                let mut st: UErrorCode = U_ZERO_ERROR;
                let en = ucal_openCountryTimeZones(c, &raw mut st);
                let cname = std::ffi::CStr::from_ptr(c).to_string_lossy().into_owned();
                for zid in enum_to_vec(en) {
                    m.entry(zid).or_insert_with(|| cname.clone());
                }
                i += 1;
            }
        }
        m
    });
    Some(map.get(id).cloned().unwrap_or_else(|| "001".to_string()))
    }
}

// ---- object layouts ----

#[repr(C)]
pub struct timezone_object_layout {
    pub err: intl_error_layout,
    pub handle: *mut ::core::ffi::c_void, // Box<String> zone ID
    pub should_delete: bool,
    pub _pad: [u8; 7],
    pub zo: [u8; 56],
}
pub const TIMEZONE_ZO_OFFSET: usize = 32;
pub const TIMEZONE_OBJECT_SIZE: usize = 88;

#[repr(C)]
pub struct dateformatter_object_layout {
    pub err: intl_error_layout,
    pub udatf: *mut UDateFormat,
    pub date_type: i32,
    pub time_type: i32,
    pub calendar: i32,
    pub _pad: i32,
    pub requested_locale: *mut ::core::ffi::c_char,
    pub zo: [u8; 56],
}
pub const DATEFORMATTER_ZO_OFFSET: usize = 48;
pub const DATEFORMATTER_OBJECT_SIZE: usize = 104;

pub fn alloc_object(size: usize, zo_offset: usize, ce: *mut zend_class_entry) -> *mut u8 {
    unsafe {
    let ce_flags = *((ce as *const u8).add(28) as *const u32);
    let default_properties_count = *((ce as *const u8).add(32) as *const i32);
    let props = 16usize
        * (default_properties_count as usize
            - if php_zend_type_core::flags_any_set(ce_flags, ZEND_ACC_USE_GUARDS) { 0 } else { 1 });
    let obj = _emalloc(size + props) as *mut u8;
    ::core::ptr::write_bytes(obj, 0, size - 56);
    let zo = obj.add(zo_offset);
    zend_object_std_init(zo as *mut ::core::ffi::c_void, ce);
    object_properties_init(zo as *mut ::core::ffi::c_void, ce);
    obj
    }
}

pub fn set_handlers(zo: *mut u8, handlers: *const zend_object_handlers) {
    unsafe {
    *((zo.add(24)) as *mut *const zend_object_handlers) = handlers;
    }
}

/// Copy std handlers then patch offset/free/dtor/clone/debug/
/// compare/get_gc (rest indices per zend_object_handlers).
pub fn init_handlers(
    handlers: *mut zend_object_handlers,
    offset: i32,
    free_obj: php_zend_layout::OptRustFn1<*mut ::core::ffi::c_void, ()>,
    dtor_obj: php_zend_layout::OptRustFn1<*mut ::core::ffi::c_void, ()>,
    clone_obj: php_zend_layout::OptRustFn1<*mut ::core::ffi::c_void, *mut ::core::ffi::c_void>,
) {
    unsafe {
    ::core::ptr::copy_nonoverlapping(&raw const std_object_handlers as *const _, handlers, 1);
    (*handlers).offset = offset;
    (*handlers).free_obj = free_obj;
    if dtor_obj.is_some() {
        (*handlers).dtor_obj = dtor_obj;
    }
    (*handlers).clone_obj = clone_obj;
    }
}

pub fn handler_set_debug(
    handlers: &mut zend_object_handlers,
    f: unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut i32) -> *mut zend_array,
) {
    (*handlers).rest[16] = f as *mut ::core::ffi::c_void;
}
pub fn handler_set_compare(
    handlers: &mut zend_object_handlers,
    f: unsafe extern "C" fn(*mut zval, *mut zval) -> i32,
) {
    (*handlers).rest[20] = f as *mut ::core::ffi::c_void;
}
pub fn handler_set_get_gc(
    handlers: &mut zend_object_handlers,
    f: unsafe extern "C" fn(
        *mut ::core::ffi::c_void,
        *mut *mut zval,
        *mut i32,
    ) -> *mut zend_array,
) {
    (*handlers).rest[18] = f as *mut ::core::ffi::c_void;
}

// ---- ext/date interop (common_date.cpp) ----

pub fn ce_of_object(mut obj: *mut ::core::ffi::c_void) -> *mut zend_class_entry {
    unsafe {
    *((obj as *const u8).wrapping_add(16) as *const *mut zend_class_entry)
    }
}
pub fn obj_of_zval(mut zv: *mut zval) -> *mut ::core::ffi::c_void {
    unsafe {
    (*zv).value.ptr
    }
}

/// timezone_convert_datetimezone: DateTimeZone/DateTime internal
/// zone -> ICU zone ID. Returns None with err set on failure.
pub fn convert_datetimezone_id(
    type_: i32,
    object: *mut u8,
    is_datetime: bool,
    err: *mut intl_error_layout,
) -> Option<String> {
    unsafe {
    // object: php_date_obj* (is_datetime) or php_timezone_obj*
    let (id, id_len): (*const ::core::ffi::c_char, usize) = match type_ {
        3 => {
            // TIMELIB_ZONETYPE_ID
            let tzinfo = if is_datetime {
                let time = *(object as *const *mut u8); // php_date_obj.time
                *(time.add(72) as *const *mut u8) // timelib_time.tz_info
            } else {
                *(object.add(8) as *const *mut u8) // tzi.tz
            };
            let name = *(tzinfo as *const *const ::core::ffi::c_char);
            (name, libc_strlen(name))
        }
        1 => {
            // TIMELIB_ZONETYPE_OFFSET
            let offset_mins: i64 = if is_datetime {
                let time = *(object as *const *mut u8);
                (*(time.add(56) as *const i32) / 60) as i64 // timelib_time.z
            } else {
                (*(object.add(8) as *const i64)) / 60 // tzi.utc_offset
            };
            if offset_mins <= -24 * 60 || offset_mins >= 24 * 60 {
                intl_errors_set(
                    err,
                    U_ILLEGAL_ARGUMENT_ERROR,
                    b"object has an time zone offset that's too large\0".as_ptr()
                        as *const ::core::ffi::c_char,
                );
                return None;
            }
            let hours = offset_mins / 60;
            let mut minutes = offset_mins - hours * 60;
            minutes *= if php_zend_type_core::value_is_positive(minutes) { 1 } else { -1 };
            return Some(format!("GMT{:+03}:{:02}", hours, minutes));
        }
        2 => {
            // TIMELIB_ZONETYPE_ABBR
            let abbr = if is_datetime {
                let time = *(object as *const *mut u8);
                *(time.add(64) as *const *const ::core::ffi::c_char) // tz_abbr
            } else {
                *(object.add(16) as *const *const ::core::ffi::c_char) // tzi.z.abbr
            };
            (abbr, libc_strlen(abbr))
        }
        _ => return None,
    };
    let id_str = String::from_utf8_lossy(::core::slice::from_raw_parts(
        id as *const u8,
        id_len,
    ))
    .into_owned();
    let created = tz_create_id(&id_str);
    if created == "Etc/Unknown" {
        let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        // spprintf via zend_spprintf
        let c_id = std::ffi::CString::new(id_str.clone()).unwrap_or_default();
        zend_spprintf(
            &raw mut msg,
            0,
            b"time zone id '%s' extracted from ext/date DateTimeZone not recognized\0".as_ptr()
                as *const ::core::ffi::c_char,
            c_id.as_ptr(),
        );
        intl_errors_set(err, U_ILLEGAL_ARGUMENT_ERROR, msg);
        _efree(msg as *mut ::core::ffi::c_void);
        return None;
    }
    Some(created)
    }
}

/// timezone_throw_exception_with_call_location
pub fn tz_throw_with_location(msg: &[u8], add_info: Option<&[u8]>) {
    unsafe {
    let fn_name = get_active_function_or_method_name();
    let fn_str = String::from_utf8_lossy(::core::slice::from_raw_parts(
        zstr_val(fn_name) as *const u8,
        zstr_len(fn_name),
    ))
    .into_owned();
    zend_string_release_ex(fn_name, false);
    let text = match add_info {
        Some(info) => format!(
            "{}(): {}\"{}\"",
            fn_str,
            String::from_utf8_lossy(&msg[..msg.len() - 1]),
            String::from_utf8_lossy(info)
        ),
        None => format!(
            "{}(): {}",
            fn_str,
            String::from_utf8_lossy(&msg[..msg.len() - 1])
        ),
    };
    let c = std::ffi::CString::new(text).unwrap_or_default();
    zend_throw_error(
        IntlException_ce_ptr.get() as *mut _,
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        c.as_ptr(),
    );
    }
}

/// timezone_process_timezone_argument: returns normalized zone
/// ID, or None (exception thrown / err set as upstream).
/// timezone_object/timezone_string both null -> PHP default zone.
pub fn process_timezone_argument(
    timezone_object: *mut ::core::ffi::c_void,
    timezone_string: *mut zend_string,
    err: *mut intl_error_layout,
) -> Option<String> {
    unsafe {
    let mut owned_string: Option<String> = None;
    if php_zend_type_core::ptr_is_absent(timezone_object.is_null()) && php_zend_type_core::ptr_is_absent(timezone_string.is_null()) {
        let tzinfo = get_timezone_info() as *const u8;
        let name = *(tzinfo as *const *const ::core::ffi::c_char);
        owned_string = Some(
            String::from_utf8_lossy(::core::slice::from_raw_parts(
                name as *const u8,
                libc_strlen(name),
            ))
            .into_owned(),
        );
    }
    if php_zend_type_core::ptr_is_present(timezone_object.is_null()) {
        let ce = ce_of_object(timezone_object);
        if instanceof_ce(ce, crate::ext_intl_stage5_handlers::timezone_ce()) {
            let to = (timezone_object as *mut u8).sub(TIMEZONE_ZO_OFFSET)
                as *mut timezone_object_layout;
            if php_zend_type_core::ptr_is_absent((*to).handle.is_null()) {
                tz_throw_with_location(
                    b"passed IntlTimeZone is not properly constructed\0",
                    None,
                );
                return None;
            }
            return Some((&*((*to).handle as *const String)).clone());
        } else if instanceof_ce(ce, php_date_get_timezone_ce()) {
            // php_timezone_obj: initialized@0 type@4 tzi@8 std@32
            let base = (timezone_object as *mut u8).sub(32);
            let type_ = *(base.add(4) as *const i32);
            return convert_datetimezone_id(type_, base, false, err);
        } else {
            // cast_object to string (handlers.cast_object = rest[14])
            let handlers = *((timezone_object as *const u8).add(24)
                as *const *const zend_object_handlers);
            let cast = (*handlers).rest[14];
            let mut tmp = zval {
                value: zend_value { lval: 0 },
                u1: IS_UNDEF,
                u2: 0,
            };
            let cast_fn: unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                *mut zval,
                i32,
            ) -> i32 = ::core::mem::transmute(cast);
            let status = cast_fn(timezone_object, &raw mut tmp, IS_STRING as i32);
            if status == SUCCESS {
                let s = tmp.value.str_0;
                owned_string = Some(
                    String::from_utf8_lossy(::core::slice::from_raw_parts(
                        zstr_val(s) as *const u8,
                        zstr_len(s),
                    ))
                    .into_owned(),
                );
                zval_ptr_dtor(&raw mut tmp);
            } else {
                if eg_exception().is_null() {
                    let ce_name = *((ce as *const u8).add(8) as *const *mut zend_string);
                    zend_throw_error(
                        ::core::ptr::null_mut(),
                        b"Object of class %s could not be converted to string\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        zstr_val(ce_name),
                    );
                }
                return None;
            }
        }
    }
    let id_bytes: Vec<u8> = match &owned_string {
        Some(s) => s.as_bytes().to_vec(),
        None => ::core::slice::from_raw_parts(
            zstr_val(timezone_string) as *const u8,
            zstr_len(timezone_string),
        )
        .to_vec(),
    };
    // intl_stringFromChar: invalid UTF-8 check on raw bytes
    let mut status: UErrorCode = U_ZERO_ERROR;
    if utf8_to_utf16_status(&id_bytes, &raw mut status).is_none() {
        tz_throw_with_location(
            b"Time zone identifier given is not a valid UTF-8 string\0",
            None,
        );
        return None;
    }
    let id_str = String::from_utf8_lossy(&id_bytes).into_owned();
    let created = tz_create_id(&id_str);
    if created == "Etc/Unknown" && id_str != "Etc/Unknown" {
        tz_throw_with_location(b"No such time zone: \0", Some(id_str.as_bytes()));
        return None;
    }
    Some(created)
    }
}

/// timezone_convert_to_datetimezone: build a DateTimeZone zval.
/// Returns false with err set on failure.
pub fn convert_to_datetimezone(
    id: &str,
    err: *mut intl_error_layout,
    ret: *mut zval,
) -> bool {
    unsafe {
    if id.starts_with("GMT") {
        object_init_ex(ret, php_date_get_timezone_ce());
        let obj = obj_of_zval(ret) as *mut u8;
        let base = obj.sub(32); // php_timezone_obj
        *base = 1; // initialized
        *(base.add(4) as *mut i32) = 1; // TIMELIB_ZONETYPE_OFFSET
        *(base.add(8) as *mut i64) = (tz_raw_offset(id) / 1000) as i64;
        true
    } else {
        let arg_str = zend_string_init(
            id.as_ptr() as *const ::core::ffi::c_char,
            id.len(),
            false,
        );
        let mut arg = zval {
            value: zend_value { lval: 0 },
            u1: IS_UNDEF,
            u2: 0,
        };
        retval_str(&raw mut arg, arg_str);
        let status = object_init_with_constructor(
            ret,
            php_date_get_timezone_ce(),
            1,
            &raw mut arg,
            ::core::ptr::null_mut(),
        );
        zval_ptr_dtor(&raw mut arg);
        if status == FAILURE {
            zend_throw_exception(
                IntlException_ce_ptr.get() as *mut _,
                b"DateTimeZone constructor threw exception\0".as_ptr()
                    as *const ::core::ffi::c_char,
                0,
            );
            return false;
        }
        let _ = err;
        true
    }
    }
}

/// intl_datetime_decompose: millis + zone ID (None zone = GMT
/// clone upstream when not localtime; here Some("GMT")).
pub fn datetime_decompose(
    obj: *mut ::core::ffi::c_void,
    err: *mut intl_error_layout,
    want_tz: bool,
) -> Option<(f64, String)> {
    unsafe {
    let ce = ce_of_object(obj);
    // php_date_obj: time@-8 relative to std
    let time_ptr = *((obj as *const u8).sub(8) as *const *mut u8);
    // getTimestamp()
    let fn_table = (ce as *const u8).add(64) as *const zend_array;
    let func = zend_hash_str_find_ptr(
        fn_table,
        b"gettimestamp\0".as_ptr() as *const ::core::ffi::c_char,
        12,
    );
    let mut retval = zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    };
    if php_zend_type_core::ptr_is_present(func.is_null()) {
        zend_call_known_function(
            func,
            obj,
            ce,
            &raw mut retval,
            0,
            ::core::ptr::null_mut(),
            ::core::ptr::null_mut(),
        );
    }
    if retval.u1 & 0xff == IS_UNDEF {
        return None;
    }
    if retval.u1 & 0xff != IS_LONG {
        zval_ptr_dtor(&raw mut retval);
        let ce_name = *((ce as *const u8).add(8) as *const *mut zend_string);
        let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        zend_spprintf(
            &raw mut msg,
            0,
            b"%s::getTimestamp() did not return an int\0".as_ptr() as *const ::core::ffi::c_char,
            zstr_val(ce_name),
        );
        intl_errors_set(err, U_INTERNAL_PROGRAM_ERROR, msg);
        _efree(msg as *mut ::core::ffi::c_void);
        return None;
    }
    if php_zend_type_core::ptr_is_absent(time_ptr.is_null()) {
        let ce_name = *((ce as *const u8).add(8) as *const *mut zend_string);
        let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        zend_spprintf(
            &raw mut msg,
            0,
            b"the %s object is not properly initialized\0".as_ptr() as *const ::core::ffi::c_char,
            zstr_val(ce_name),
        );
        intl_errors_set(err, U_ILLEGAL_ARGUMENT_ERROR, msg);
        _efree(msg as *mut ::core::ffi::c_void);
        return None;
    }
    let us = *(time_ptr.add(48) as *const i64);
    let millis = retval.value.lval as f64 * 1000.0 + (us / 1000) as f64;
    let is_localtime = *(time_ptr.add(228) as *const u32);
    // Upstream intl_zval_to_millis passes tz=NULL: no zone
    // conversion (abbreviation zones like CEST must not fail).
    let zone_id = if !want_tz {
        String::new()
    } else if php_zend_type_core::value_is_zero(is_localtime) {
        "GMT".to_string()
    } else {
        let zone_type = *(time_ptr.add(232) as *const u32) as i32;
        // php_date_obj base = obj - 8
        match convert_datetimezone_id(zone_type, (obj as *mut u8).sub(8), true, err) {
            Some(id) => id,
            None => {
                intl_errors_set(
                    err,
                    U_ILLEGAL_ARGUMENT_ERROR,
                    b"could not convert DateTime's time zone\0".as_ptr()
                        as *const ::core::ffi::c_char,
                );
                return None;
            }
        }
    };
    Some((millis, zone_id))
    }
}

/// intl_zval_to_millis (common_date.cpp). NaN + err set on error.
pub fn zval_to_millis(z: *mut zval, err: *mut intl_error_layout) -> f64 {
    unsafe {
    if php_zend_type_core::ptr_is_present(err.is_null()) && php_zend_type_core::value_is_positive((*err).code) {
        return f64::NAN;
    }
    let z = zval_deref(z);
    match (*z).u1 & 0xff {
        IS_STRING => {
            let s = (*z).value.str_0;
            let mut lval: i64 = 0;
            let mut dval: f64 = 0.0;
            let mut oflow: i32 = 0;
            let mut trailing = false;
            let rc = _is_numeric_string_ex(
                zstr_val(s),
                zstr_len(s),
                &raw mut lval,
                &raw mut dval,
                false,
                &raw mut oflow,
                &raw mut trailing,
            );
            if rc as u32 == IS_DOUBLE {
                dval * 1000.0
            } else if rc as u32 == IS_LONG {
                lval as f64 * 1000.0
            } else {
                let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
                zend_spprintf(
                    &raw mut msg,
                    0,
                    b"string '%s' is not numeric, which would be required for it to be a valid date\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    zstr_val(s),
                );
                intl_errors_set(err, U_ILLEGAL_ARGUMENT_ERROR, msg);
                _efree(msg as *mut ::core::ffi::c_void);
                f64::NAN
            }
        }
        IS_LONG => (*z).value.lval as f64 * 1000.0,
        IS_DOUBLE => f64::from_bits((*z).value.lval as u64) * 1000.0,
        IS_OBJECT => {
            let obj = obj_of_zval(z);
            let ce = ce_of_object(obj);
            if instanceof_ce(ce, php_date_get_interface_ce()) {
                match datetime_decompose(obj, err, false) {
                    Some((millis, _)) => millis,
                    None => f64::NAN,
                }
            } else if instanceof_ce(
                ce,
                crate::ext_intl_stage5_handlers::calendar_ce(),
            ) {
                let co = (obj as *mut u8).sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
                if php_zend_type_core::ptr_is_absent((*co).handle.is_null()) {
                    intl_errors_set(
                        err,
                        U_ILLEGAL_ARGUMENT_ERROR,
                        b"IntlCalendar object is not properly constructed\0".as_ptr()
                            as *const ::core::ffi::c_char,
                    );
                    f64::NAN
                } else {
                    let mut status: UErrorCode = U_ZERO_ERROR;
                    let rv = ucal_getMillis((*co).handle as *mut UCalendar, &raw mut status);
                    if php_zend_type_core::value_is_positive(status) {
                        intl_errors_set(
                            err,
                            status,
                            b"call to internal Calendar::getTime() has failed\0".as_ptr()
                                as *const ::core::ffi::c_char,
                        );
                    }
                    rv
                }
            } else {
                intl_errors_set(
                    err,
                    U_ILLEGAL_ARGUMENT_ERROR,
                    b"invalid object type for date/time (only IntlCalendar and DateTimeInterface permitted)\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                );
                f64::NAN
            }
        }
        _ => {
            intl_errors_set(
                err,
                U_ILLEGAL_ARGUMENT_ERROR,
                b"invalid PHP type for date\0".as_ptr() as *const ::core::ffi::c_char,
            );
            f64::NAN
        }
    }
    }
}

/// INTL_CHECK_STATUS(err,msg) for plain status: true = failed
/// (RETURN_FALSE set).
pub fn check_status_plain(status: UErrorCode, msg: &[u8], rv: *mut zval) -> bool {
    unsafe {
    intl_error_set_code(::core::ptr::null_mut(), status);
    if php_zend_type_core::value_is_positive(status) {
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            msg.as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(rv), false);
        return true;
    }
    false
    }
}

pub fn try_assign_ref_bool(zv: *mut zval, value: bool) {
    unsafe {
    if (*zv).u1 & 0xff == IS_REFERENCE {
        let ref_ = (*zv).value.ref_0;
        let sources = *((ref_ as *const u8).add(24) as *const *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(sources.is_null()) {
            zend_try_assign_typed_ref_bool(ref_, value);
            return;
        }
        let target = (ref_ as *mut u8).add(8) as *mut zval;
        zval_ptr_safe_dtor(target);
        retval_bool(&mut *(target), value);
    } else {
        zval_ptr_safe_dtor(zv);
        retval_bool(&mut *(zv), value);
    }
    }
}

/// hasThis(): execute_data This is object.
pub fn has_this(execute_data: *mut zend_execute_data) -> bool {
    !this_ptr(execute_data).is_null()
    }

/// Argument position helper: method arg n (1-based in method)
/// is n, in function form n+1 (object first). Upstream macros
/// take zpp position (function form) and subtract when hasThis.
pub fn arg_pos(execute_data: *mut zend_execute_data, zpp_pos: u32) -> u32 {
    if has_this(execute_data) {
        zpp_pos - 1
    } else {
        zpp_pos
    }
    }

pub fn value_error_out_of_bound(
    execute_data: *mut zend_execute_data,
    value: i64,
    zpp_pos: u32,
) -> bool {
    unsafe {
    if !crate::intl_core::int32_arg_valid(value) {
        zend_argument_value_error(
            arg_pos(execute_data, zpp_pos),
            b"must be between %d and %d\0".as_ptr() as *const ::core::ffi::c_char,
            i32::MIN,
            i32::MAX,
        );
        return true;
    }
    false
    }
}

/// zend_call_known_instance_method_with_1_params is a static
/// inline upstream (not exported); equivalent via
/// zend_call_known_function.
pub fn zend_call_known_instance_method_with_1_params(
    fn_: *mut ::core::ffi::c_void,
    obj: *mut ::core::ffi::c_void,
    retval: *mut zval,
    param1: *mut zval,
) {
    unsafe {
    let mut tmp = zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    };
    let rv = if php_zend_type_core::ptr_is_absent(retval.is_null()) {
        &raw mut tmp
    } else {
        retval
    };
    zend_call_known_function(
        fn_,
        obj,
        ce_of_object(obj),
        rv,
        1,
        param1,
        ::core::ptr::null_mut(),
    );
    if php_zend_type_core::ptr_is_absent(retval.is_null()) && tmp.u1 & 0xff != IS_UNDEF {
        zval_ptr_dtor(&raw mut tmp);
    }
    }
}

/// zend_object_store_ctor_failed is a static inline upstream:
/// gc.type_info |= IS_OBJ_DESTRUCTOR_CALLED (1<<8).
pub fn zend_object_store_ctor_failed(obj: *mut ::core::ffi::c_void) {
    unsafe {
    *((obj as *mut u8).add(4) as *mut u32) |= 1 << 8;
    }
}

/// try_convert_to_string is a static inline upstream wrapping
/// _try_convert_to_string.
pub fn try_convert_to_string(zv: *mut zval) -> bool {
    unsafe {
    _try_convert_to_string(zv)
    }
}

/// zend_call_method_with_{0,1}_params are static inlines
/// upstream; equivalent via function_table lookup +
/// zend_call_known_function.
fn call_method_impl(
    obj: *mut ::core::ffi::c_void,
    ce: *mut zend_class_entry,
    method_name: *const ::core::ffi::c_char,
    retval: *mut zval,
    params: *mut zval,
    param_count: u32,
) -> *mut zval {
    unsafe {
    let ce = if php_zend_type_core::ptr_is_absent(ce.is_null()) { ce_of_object(obj) } else { ce };
    let fn_table = (ce as *const u8).add(64) as *const zend_array;
    let func = zend_hash_str_find_ptr(fn_table, method_name, libc_strlen(method_name));
    if php_zend_type_core::ptr_is_absent(func.is_null()) {
        return ::core::ptr::null_mut();
    }
    zend_call_known_function(
        func,
        obj,
        ce,
        retval,
        param_count,
        params,
        ::core::ptr::null_mut(),
    );
    retval
    }
}
pub fn zend_call_method_with_0_params(
    obj: *mut ::core::ffi::c_void,
    ce: *mut zend_class_entry,
    _fn_proxy: *mut *mut ::core::ffi::c_void,
    method_name: *const ::core::ffi::c_char,
    retval: *mut zval,
) -> *mut zval {
    call_method_impl(obj, ce, method_name, retval, ::core::ptr::null_mut(), 0)
    }
pub fn zend_call_method_with_1_params(
    obj: *mut ::core::ffi::c_void,
    ce: *mut zend_class_entry,
    _fn_proxy: *mut *mut ::core::ffi::c_void,
    method_name: *const ::core::ffi::c_char,
    retval: *mut zval,
    param1: *mut zval,
) -> *mut zval {
    call_method_impl(obj, ce, method_name, retval, param1, 1)
    }

pub fn zend_call_known_instance_method_with_2_params(
    fn_: *mut ::core::ffi::c_void,
    obj: *mut ::core::ffi::c_void,
    retval: *mut zval,
    param1: *mut zval,
    param2: *mut zval,
) {
    unsafe {
    let mut params = [*param1, *param2];
    let mut tmp = zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    };
    let rv = if php_zend_type_core::ptr_is_absent(retval.is_null()) { &raw mut tmp } else { retval };
    zend_call_known_function(
        fn_,
        obj,
        ce_of_object(obj),
        rv,
        2,
        params.as_mut_ptr(),
        ::core::ptr::null_mut(),
    );
    if php_zend_type_core::ptr_is_absent(retval.is_null()) && tmp.u1 & 0xff != IS_UNDEF {
        zval_ptr_dtor(&raw mut tmp);
    }
    }
}

/// Z_PARAM_OBJ_OR_STR_OR_NULL equivalent over a zval:
/// (object, string), both null for null/missing.
pub fn timezone_arg_zval(
    z: *mut zval,
    pos: u32,
) -> Option<(*mut ::core::ffi::c_void, *mut zend_string)> {
    unsafe {
    if php_zend_type_core::ptr_is_absent(z.is_null()) {
        return Some((::core::ptr::null_mut(), ::core::ptr::null_mut()));
    }
    let z = zval_deref(z);
    match (*z).u1 & 0xff {
        IS_NULL => Some((::core::ptr::null_mut(), ::core::ptr::null_mut())),
        IS_STRING => Some((::core::ptr::null_mut(), (*z).value.str_0)),
        IS_OBJECT => Some((obj_of_zval(z), ::core::ptr::null_mut())),
        _ => {
            zend_argument_type_error(
                pos,
                b"must be of type object|string|null, %s given\0".as_ptr()
                    as *const ::core::ffi::c_char,
                zend_zval_value_name(z),
            );
            None
        }
    }
    }
}

/// instanceof_function: identity or instanceof_function_slow.
pub fn instanceof_ce(
    instance_ce: *mut zend_class_entry,
    ce: *mut zend_class_entry,
) -> bool {
    unsafe {
    instance_ce == ce || instanceof_function_slow(instance_ce, ce)
    }
}
