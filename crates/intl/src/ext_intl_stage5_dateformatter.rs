// Round 522 stage 5: IntlDateFormatter hand translation
// (upstream dateformat/dateformat_create.cpp,
// dateformat_class.c, dateformat_attr.c,
// dateformat_attrcpp.cpp, dateformat_format.c,
// dateformat_format_object.cpp, dateformat_parse.c,
// dateformat_helpers.cpp). The C parts bind ICU udat_*
// directly; the C++ parts bind ICU DateFormat/Calendar/
// TimeZone -- translated to Rust binding the ICU 74 C API
// (udat_*/ucal_*); ext/intl C/C++ never compiled/linked
// as-is.
//
// Adoption equivalent: upstream adopts a Calendar/TimeZone
// into the DateFormat. Here the formatter calendar is a
// cloned UCalendar with the chosen zone set on it, handed
// to udat_setCalendar (ICU clones it again), so
// getCalendarObject/getTimeZoneId/format observe the same
// calendar+zone pair.

use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;
use crate::ext_intl_stage4_common::*;
use crate::ext_intl_stage5_arginfo::*;
use crate::ext_intl_stage5_calendar::{
    cal_fetch_no_reset, cal_handle, cal_zone_id, calendar_ce, calendar_object_create,
    open_calendar,
};
use crate::ext_intl_stage5_common::*;
use crate::ext_intl_stage5_handlers::timezone_object_construct;

pub static IntlDateFormatter_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());

static DATEFORMATTER_HANDLERS: php_zend_helpers::SyncCell<zend_object_handlers> = php_zend_helpers::SyncCell::new(zend_object_handlers {
    offset: 0,
    _pad: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    rest: [::core::ptr::null_mut(); 22],
});

// ---- object plumbing ----

fn dfo_fetch_no_reset(object: *mut zval) -> *mut dateformatter_object_layout {
    unsafe {
    (obj_of_zval(object) as *mut u8).sub(DATEFORMATTER_ZO_OFFSET)
        as *mut dateformatter_object_layout
    }
}
/// DATE_FORMAT_METHOD_FETCH_OBJECT_NO_CHECK
fn dfo_fetch(object: *mut zval) -> *mut dateformatter_object_layout {
    unsafe {
    let dfo = dfo_fetch_no_reset(object);
    intl_error_reset(&raw mut (*dfo).err as *mut intl_error);
    dfo
    }
}
/// DATE_FORMAT_METHOD_FETCH_OBJECT: null when Error thrown.
fn dfo_fetch_constructed(object: *mut zval) -> *mut dateformatter_object_layout {
    unsafe {
    let dfo = dfo_fetch(object);
    if php_zend_type_core::ptr_is_absent((*dfo).udatf.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Found unconstructed IntlDateFormatter\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut();
    }
    dfo
    }
}
fn dfo_intern(dfo: *mut dateformatter_object_layout) -> *mut intl_object_layout {
    dfo as *mut intl_object_layout
}

fn dateformatter_free_obj(object: *mut ::core::ffi::c_void) {
    unsafe {
    let dfo = (object as *mut u8).sub(DATEFORMATTER_ZO_OFFSET)
        as *mut dateformatter_object_layout;
    zend_object_std_dtor(object);
    if php_zend_type_core::ptr_is_present((*dfo).requested_locale.is_null()) {
        _efree((*dfo).requested_locale as *mut ::core::ffi::c_void);
        (*dfo).requested_locale = ::core::ptr::null_mut();
    }
    // dateformat_data_free
    if php_zend_type_core::ptr_is_present((*dfo).udatf.is_null()) {
        udat_close((*dfo).udatf);
        (*dfo).udatf = ::core::ptr::null_mut();
    }
    intl_error_reset(&raw mut (*dfo).err as *mut intl_error);
    }
}

fn dateformatter_create_object(
    ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let obj = alloc_object(DATEFORMATTER_OBJECT_SIZE, DATEFORMATTER_ZO_OFFSET, ce);
    let dfo = obj as *mut dateformatter_object_layout;
    intl_error_init(&raw mut (*dfo).err);
    (*dfo).udatf = ::core::ptr::null_mut();
    (*dfo).date_type = 0;
    (*dfo).time_type = 0;
    (*dfo).calendar = -1;
    (*dfo).requested_locale = ::core::ptr::null_mut();
    let zo = obj.add(DATEFORMATTER_ZO_OFFSET);
    set_handlers(zo, (DATEFORMATTER_HANDLERS.as_ptr() as *const _));
    zo as *mut ::core::ffi::c_void
    }
}

fn dateformatter_clone_obj(
    object: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let dfo = (object as *mut u8).sub(DATEFORMATTER_ZO_OFFSET)
        as *mut dateformatter_object_layout;
    let ce = ce_of_object(object);
    let new_obj = dateformatter_create_object(ce);
    let new_dfo = (new_obj as *mut u8).sub(DATEFORMATTER_ZO_OFFSET)
        as *mut dateformatter_object_layout;
    zend_objects_clone_members(new_obj, object);
    (*new_dfo).date_type = (*dfo).date_type;
    (*new_dfo).time_type = (*dfo).time_type;
    (*new_dfo).calendar = (*dfo).calendar;
    if php_zend_type_core::ptr_is_present((*dfo).requested_locale.is_null()) {
        (*new_dfo).requested_locale = _estrdup((*dfo).requested_locale);
    }
    if php_zend_type_core::ptr_is_present((*dfo).udatf.is_null()) {
        let mut error: UErrorCode = U_ZERO_ERROR;
        (*new_dfo).udatf = udat_clone((*dfo).udatf, &raw mut error);
        if php_zend_type_core::value_is_positive(error) {
            zend_throw_error(
                ::core::ptr::null_mut(),
                b"Failed to clone IntlDateFormatter\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
        }
    } else {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Cannot clone uninitialized IntlDateFormatter\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
    }
    new_obj
    }
}

pub fn dateformat_register_IntlDateFormatter_class() {
    unsafe {
    let ce = register_internal_class(
        b"IntlDateFormatter\0",
        &raw const CLASS_INTLDATEFORMATTER_METHODS as *const zend_function_entry,
        ZEND_ACC_NOT_SERIALIZABLE,
    );
    IntlDateFormatter_ce_ptr.set(ce);
    for (name, value) in [
        (&b"FULL\0"[..], 0i64),
        (b"LONG\0", 1),
        (b"MEDIUM\0", 2),
        (b"SHORT\0", 3),
        (b"NONE\0", -1),
        (b"RELATIVE_FULL\0", 128),
        (b"RELATIVE_LONG\0", 129),
        (b"RELATIVE_MEDIUM\0", 130),
        (b"RELATIVE_SHORT\0", 131),
        (b"PATTERN\0", -2),
        (b"GREGORIAN\0", 1),
        (b"TRADITIONAL\0", 0),
    ] {
        declare_long_const(ce, name, value);
    }
    (*ce).create_object = Some(dateformatter_create_object);
    (*ce).default_object_handlers =
        (DATEFORMATTER_HANDLERS.as_ptr() as *const _) as *const ::core::ffi::c_void;
    // dtor_obj stays std (memcpy'd in init_handlers copy);
    // upstream overrides only offset/clone/free, no debug info.
    init_handlers(
        DATEFORMATTER_HANDLERS.as_ptr(),
        DATEFORMATTER_ZO_OFFSET as i32,
        Some(dateformatter_free_obj),
        None,
        Some(dateformatter_clone_obj),
    );
    }
}

// ---- argument helpers ----

/// Z_PARAM_OBJ_OR_STR_OR_NULL equivalent over a zval.
fn timezone_arg(
    execute_data: *mut zend_execute_data,
    z: *mut zval,
    pos: u32,
) -> Option<(*mut ::core::ffi::c_void, *mut zend_string)> {
    unsafe {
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
            let _ = execute_data;
            None
        }
    }
    }
}

/// Z_PARAM_OBJ_OF_CLASS_OR_LONG_OR_NULL equivalent.
fn calendar_arg(
    z: *mut zval,
    pos: u32,
) -> Option<(*mut ::core::ffi::c_void, i64, bool)> {
    unsafe {
    let z = zval_deref(z);
    match (*z).u1 & 0xff {
        IS_NULL => Some((::core::ptr::null_mut(), 0, true)),
        IS_LONG => Some((::core::ptr::null_mut(), (*z).value.lval, false)),
        IS_OBJECT => {
            let obj = obj_of_zval(z);
            if instanceof_ce(ce_of_object(obj), calendar_ce()) {
                Some((obj, 0, false))
            } else {
                zend_argument_type_error(
                    pos,
                    b"must be of type IntlCalendar|int|null, %s given\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    zend_zval_value_name(z),
                );
                None
            }
        }
        _ => {
            zend_argument_type_error(
                pos,
                b"must be of type IntlCalendar|int|null, %s given\0".as_ptr()
                    as *const ::core::ffi::c_char,
                zend_zval_value_name(z),
            );
            None
        }
    }
    }
}

/// datefmt_process_calendar_arg: returns (cal, cal_type,
/// owned). cal is a fresh UCalendar the caller owns in all
/// cases here (object calendars are cloned), which matches
/// upstream adopt/setCalendar outcomes.
fn process_calendar_arg(
    calendar_obj: *mut ::core::ffi::c_void,
    calendar_long: i64,
    calendar_is_null: bool,
    locale: *const ::core::ffi::c_char,
    err: *mut intl_error_layout,
    zone_for_owned: Option<&str>,
) -> Option<(*mut UCalendar, i64, bool)> {
    unsafe {
    let mut status: UErrorCode = U_ZERO_ERROR;
    let (cal, cal_type, owned) = if calendar_is_null {
        (
            open_calendar(zone_for_owned.unwrap_or("GMT"), locale, 1, &raw mut status),
            1i64,
            true,
        )
    } else if php_zend_type_core::ptr_is_absent(calendar_obj.is_null()) {
        if php_zend_type_core::value_is_nonzero(calendar_long) && php_zend_type_core::value_is_not_one(calendar_long) {
            intl_errors_set(
                err,
                U_ILLEGAL_ARGUMENT_ERROR,
                b"Invalid value for calendar type; it must be one of IntlDateFormatter::TRADITIONAL (locale's default calendar) or IntlDateFormatter::GREGORIAN. Alternatively, it can be an IntlCalendar object\0"
                    .as_ptr() as *const ::core::ffi::c_char,
            );
            return None;
        }
        (
            open_calendar(
                zone_for_owned.unwrap_or("GMT"),
                locale,
                calendar_long as i32,
                &raw mut status,
            ),
            calendar_long,
            true,
        )
    } else {
        // calendar_fetch_native_calendar
        let mut zv = zval {
            value: zend_value { ptr: calendar_obj },
            u1: IS_OBJECT,
            u2: 0,
        };
        let co = cal_fetch_no_reset(&raw mut zv);
        if php_zend_type_core::ptr_is_absent((*co).handle.is_null()) {
            intl_errors_set(
                err,
                U_ILLEGAL_ARGUMENT_ERROR,
                b"Found unconstructed IntlCalendar object\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            return None;
        }
        (ucal_clone(cal_handle(co), &raw mut status), -1i64, false)
    };
    if php_zend_type_core::ptr_is_absent(cal.is_null()) && php_zend_type_core::value_is_nonpositive(status) {
        status = U_MEMORY_ALLOCATION_ERROR;
    }
    if php_zend_type_core::value_is_positive(status) {
        if php_zend_type_core::ptr_is_present(cal.is_null()) {
            ucal_close(cal);
        }
        intl_errors_set(
            err,
            U_ILLEGAL_ARGUMENT_ERROR,
            b"Failure instantiating calendar\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return None;
    }
    Some((cal, cal_type, owned))
    }
}

fn set_cal_zone(cal: *mut UCalendar, zone_id: &str) {
    unsafe {
    let u = utf8_to_utf16(zone_id.as_bytes()).unwrap_or_default();
    let mut status: UErrorCode = U_ZERO_ERROR;
    ucal_setTimeZone(cal, u.as_ptr(), u.len() as i32, &raw mut status);
    }
}

fn valid_ctor_style(v: i64) -> bool {
    matches!(v, 0 | 1 | 2 | 3 | 128 | 129 | 130 | 131 | -1 | -2)
}

/// datefmt_ctor. object_zv is return_value (create) or
/// ZEND_THIS (constructor). Returns success.
fn datefmt_ctor(
    execute_data: *mut zend_execute_data,
    object_zv: *mut zval,
) -> bool {
    unsafe {
    let mut locale_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut locale_len: usize = 0;
    let mut date_type: i64 = 0; // UDAT_FULL
    let mut time_type: i64 = 0;
    let mut timezone_z: *mut zval = ::core::ptr::null_mut();
    let mut calendar_z: *mut zval = ::core::ptr::null_mut();
    let mut pattern_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut pattern_len: usize = 0;
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"s!|llzzs!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut locale_str,
        &raw mut locale_len,
        &raw mut date_type,
        &raw mut time_type,
        &raw mut timezone_z,
        &raw mut calendar_z,
        &raw mut pattern_str,
        &raw mut pattern_len,
    ) == FAILURE
    {
        return false;
    }
    let dfo = dfo_fetch(object_zv);
    if php_zend_type_core::ptr_is_present((*dfo).udatf.is_null()) {
        intl_errors_set(
            &raw mut (*dfo).err,
            U_ILLEGAL_ARGUMENT_ERROR,
            b"cannot call constructor twice\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return false;
    }
    if !valid_ctor_style(date_type) {
        intl_error_set(
            ::core::ptr::null_mut(),
            U_ILLEGAL_ARGUMENT_ERROR,
            b"invalid date format style\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return false;
    }
    if !valid_ctor_style(time_type) {
        intl_error_set(
            ::core::ptr::null_mut(),
            U_ILLEGAL_ARGUMENT_ERROR,
            b"invalid time format style\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return false;
    }
    if date_type == -2 && time_type != -2 {
        intl_error_set(
            ::core::ptr::null_mut(),
            U_ILLEGAL_ARGUMENT_ERROR,
            b"datefmt_create: time format must be IntlDateFormatter::PATTERN if date format is IntlDateFormatter::PATTERN\0"
                .as_ptr() as *const ::core::ffi::c_char,
        );
        return false;
    }
    if intl_check_locale_len(locale_len) {
        return false;
    }
    let orig_locale_len = locale_len;
    if php_zend_type_core::value_is_zero(locale_len) {
        locale_str = intl_locale_get_default() as *mut ::core::ffi::c_char;
        locale_len = libc_strlen(locale_str);
    }
    let canonicalized = canonicalize_locale_string(locale_str);
    let final_locale = if php_zend_type_core::ptr_is_absent(canonicalized.is_null()) {
        locale_str
    } else {
        canonicalized
    };
    // Locale::isBogus / ISO3 language check. ICU C API has no
    // isBogus; a bogus locale yields empty ISO3 language for
    // multi-char names, and single-char non-C is rejected
    // explicitly, matching the measured oracle cases.
    let iso3 = uloc_getISO3Language(final_locale);
    let iso3_empty = php_zend_type_core::ptr_is_absent(iso3.is_null()) || *iso3 == 0;
    if (php_zend_type_core::value_is_one(orig_locale_len) && *locale_str != b'C' as ::core::ffi::c_char)
        || (orig_locale_len > 1 && iso3_empty)
    {
        zend_argument_value_error(
            1,
            b"\"%s\" is invalid\0".as_ptr() as *const ::core::ffi::c_char,
            locale_str,
        );
        if php_zend_type_core::ptr_is_present(canonicalized.is_null()) {
            _efree(canonicalized as *mut ::core::ffi::c_void);
        }
        return intl_error_get_code(::core::ptr::null_mut()) <= 0;
    }
    // calendar + timezone arguments
    let (timezone_object, timezone_string) = if php_zend_type_core::ptr_is_absent(timezone_z.is_null()) {
        (::core::ptr::null_mut(), ::core::ptr::null_mut())
    } else {
        match timezone_arg(execute_data, timezone_z, 4) {
            Some(v) => v,
            None => {
                if php_zend_type_core::ptr_is_present(canonicalized.is_null()) {
                    _efree(canonicalized as *mut ::core::ffi::c_void);
                }
                return false;
            }
        }
    };
    let (calendar_obj, calendar_long, calendar_is_null) = if php_zend_type_core::ptr_is_absent(calendar_z.is_null()) {
        (::core::ptr::null_mut(), 0, true)
    } else {
        match calendar_arg(calendar_z, 5) {
            Some(v) => v,
            None => {
                if php_zend_type_core::ptr_is_present(canonicalized.is_null()) {
                    _efree(canonicalized as *mut ::core::ffi::c_void);
                }
                return false;
            }
        }
    };
    let explicit_tz = php_zend_type_core::ptr_is_present(timezone_object.is_null()) || php_zend_type_core::ptr_is_present(timezone_string.is_null());
    let calendar_owned = calendar_is_null || php_zend_type_core::ptr_is_absent(calendar_obj.is_null());
    // Timezone first when it will be needed, so an owned
    // calendar can be opened directly in that zone; upstream
    // opens the calendar then adopts the zone into the
    // formatter, with the same observable result. The
    // process order for errors: upstream processes calendar
    // before timezone; an unconstructed calendar object with
    // a bad timezone therefore reports the calendar first.
    if !calendar_owned {
        // validate calendar object before timezone processing
        let mut zv = zval {
            value: zend_value { ptr: calendar_obj },
            u1: IS_OBJECT,
            u2: 0,
        };
        let co = cal_fetch_no_reset(&raw mut zv);
        if php_zend_type_core::ptr_is_absent((*co).handle.is_null()) {
            intl_errors_set(
                &raw mut (*dfo).err,
                U_ILLEGAL_ARGUMENT_ERROR,
                b"Found unconstructed IntlCalendar object\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(canonicalized.is_null()) {
                _efree(canonicalized as *mut ::core::ffi::c_void);
            }
            return false;
        }
    }
    if calendar_owned && !calendar_is_null && php_zend_type_core::value_is_nonzero(calendar_long) && php_zend_type_core::value_is_not_one(calendar_long) {
        intl_errors_set(
            &raw mut (*dfo).err,
            U_ILLEGAL_ARGUMENT_ERROR,
            b"Invalid value for calendar type; it must be one of IntlDateFormatter::TRADITIONAL (locale's default calendar) or IntlDateFormatter::GREGORIAN. Alternatively, it can be an IntlCalendar object\0"
                .as_ptr() as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(canonicalized.is_null()) {
            _efree(canonicalized as *mut ::core::ffi::c_void);
        }
        return false;
    }
    let zone_id: Option<String> = if explicit_tz || calendar_owned {
        match process_timezone_argument(
            timezone_object,
            timezone_string,
            &raw mut (*dfo).err,
        ) {
            Some(z) => Some(z),
            None => {
                if php_zend_type_core::ptr_is_present(canonicalized.is_null()) {
                    _efree(canonicalized as *mut ::core::ffi::c_void);
                }
                return false;
            }
        }
    } else {
        None
    };
    let Some((cal, calendar_type, _owned)) = process_calendar_arg(
        calendar_obj,
        calendar_long,
        calendar_is_null,
        final_locale,
        &raw mut (*dfo).err,
        zone_id.as_deref(),
    ) else {
        if php_zend_type_core::ptr_is_present(canonicalized.is_null()) {
            _efree(canonicalized as *mut ::core::ffi::c_void);
        }
        return false;
    };
    if !calendar_owned {
        if let Some(z) = &zone_id {
            set_cal_zone(cal, z);
        }
    }
    // pattern
    let mut pattern_u: Vec<u16> = Vec::new();
    if php_zend_type_core::ptr_is_present(pattern_str.is_null()) && php_zend_type_core::value_is_positive(pattern_len) {
        let bytes = ::core::slice::from_raw_parts(pattern_str as *const u8, pattern_len);
        match utf8_to_utf16_status(bytes, &raw mut (*dfo).err.code) {
            Some(u) => pattern_u = u,
            None => {
                intl_error_set(
                    ::core::ptr::null_mut(),
                    (*dfo).err.code,
                    b"error converting pattern to UTF-16\0".as_ptr()
                        as *const ::core::ffi::c_char,
                );
                ucal_close(cal);
                if php_zend_type_core::ptr_is_present(canonicalized.is_null()) {
                    _efree(canonicalized as *mut ::core::ffi::c_void);
                }
                return false;
            }
        }
    }
    (*dfo).udatf = udat_open(
        time_type as i32,
        date_type as i32,
        final_locale,
        ::core::ptr::null(),
        0,
        if pattern_u.is_empty() {
            ::core::ptr::null()
        } else {
            pattern_u.as_ptr()
        },
        pattern_u.len() as i32,
        &raw mut (*dfo).err.code,
    );
    if php_zend_type_core::ptr_is_present(pattern_str.is_null()) && php_zend_type_core::value_is_positive(pattern_len) && php_zend_type_core::ptr_is_present((*dfo).udatf.is_null()) {
        udat_applyPattern((*dfo).udatf, 1, pattern_u.as_ptr(), pattern_u.len() as i32);
        if php_zend_type_core::value_is_positive((*dfo).err.code) {
            intl_error_set(
                ::core::ptr::null_mut(),
                (*dfo).err.code,
                b"error applying pattern\0".as_ptr() as *const ::core::ffi::c_char,
            );
            ucal_close(cal);
            if php_zend_type_core::ptr_is_present(canonicalized.is_null()) {
                _efree(canonicalized as *mut ::core::ffi::c_void);
            }
            return false;
        }
    }
    if php_zend_type_core::value_is_nonpositive((*dfo).err.code) && php_zend_type_core::ptr_is_present((*dfo).udatf.is_null()) {
        udat_setCalendar((*dfo).udatf, cal);
        ucal_close(cal);
    } else {
        intl_error_set(
            ::core::ptr::null_mut(),
            (*dfo).err.code,
            b"date formatter creation failed\0".as_ptr() as *const ::core::ffi::c_char,
        );
        ucal_close(cal);
        if php_zend_type_core::ptr_is_present(canonicalized.is_null()) {
            _efree(canonicalized as *mut ::core::ffi::c_void);
        }
        return false;
    }
    (*dfo).date_type = date_type as i32;
    (*dfo).time_type = time_type as i32;
    (*dfo).calendar = calendar_type as i32;
    (*dfo).requested_locale = _estrdup(final_locale);
    if php_zend_type_core::ptr_is_present(canonicalized.is_null()) {
        _efree(canonicalized as *mut ::core::ffi::c_void);
    }
    intl_error_get_code(::core::ptr::null_mut()) <= 0
    }
}
#[no_mangle]

pub fn zif_datefmt_create(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    object_init_ex(return_value, IntlDateFormatter_ce_ptr.get());
    if !datefmt_ctor(execute_data, return_value) {
        zval_ptr_dtor(return_value);
        retval_null(&mut *(return_value));
    }
    }
}

pub fn zim_IntlDateFormatter___construct(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    unsafe {
    let globals = crate::ext_intl_stage3_common::intl_globals.as_ptr() as *mut u8;
    let old_use_exceptions = *(globals.add(56) as *const bool);
    let old_error_level = *(globals.add(48) as *const i64);
    *(globals.add(56) as *mut bool) = true;
    *(globals.add(48) as *mut i64) = 0;
    let this = this_ptr(execute_data);
    datefmt_ctor(execute_data, this);
    *(globals.add(56) as *mut bool) = old_use_exceptions;
    *(globals.add(48) as *mut i64) = old_error_level;
    }
}

// ---- attribute handlers ----

fn noarg_fetch(
    execute_data: *mut zend_execute_data,
) -> *mut dateformatter_object_layout {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"O\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        IntlDateFormatter_ce_ptr.get(),
    ) == FAILURE
    {
        return ::core::ptr::null_mut();
    }
    dfo_fetch_constructed(object)
    }
}
#[no_mangle]

pub fn zif_datefmt_get_datetype(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let dfo = noarg_fetch(execute_data);
    if php_zend_type_core::ptr_is_absent(dfo.is_null()) {
        return;
    }
    if check_status(
        dfo_intern(dfo),
        b"Error getting formatter datetype.\0",
        return_value,
    ) {
        return;
    }
    retval_long(&mut *(return_value), (*dfo).date_type as i64);
    }
}
#[no_mangle]

pub fn zif_datefmt_get_timetype(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let dfo = noarg_fetch(execute_data);
    if php_zend_type_core::ptr_is_absent(dfo.is_null()) {
        return;
    }
    if check_status(
        dfo_intern(dfo),
        b"Error getting formatter timetype.\0",
        return_value,
    ) {
        return;
    }
    retval_long(&mut *(return_value), (*dfo).time_type as i64);
    }
}
#[no_mangle]

pub fn zif_datefmt_get_pattern(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let dfo = noarg_fetch(execute_data);
    if php_zend_type_core::ptr_is_absent(dfo.is_null()) {
        return;
    }
    let mut cap: i32 = 64;
    loop {
        let mut buf = vec![0u16; cap as usize];
        (*dfo).err.code = U_ZERO_ERROR;
        let length = udat_toPattern(
            (*dfo).udatf,
            0,
            buf.as_mut_ptr(),
            cap,
            &raw mut (*dfo).err.code,
        );
        if (*dfo).err.code == U_BUFFER_OVERFLOW_ERROR && length >= cap {
            cap = length + 1;
            continue;
        }
        if check_status(
            dfo_intern(dfo),
            b"Error getting formatter pattern\0",
            return_value,
        ) {
            return;
        }
        let n = length.max(0).min(cap) as usize;
        retval_utf16(return_value, &buf[..n], &raw mut (*dfo).err);
        return;
    }
    }
}
#[no_mangle]

pub fn zif_datefmt_set_pattern(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut value_len: usize = 0;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Os\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        IntlDateFormatter_ce_ptr.get(),
        &raw mut value,
        &raw mut value_len,
    ) == FAILURE
    {
        return;
    }
    let dfo = dfo_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(dfo.is_null()) {
        return;
    }
    let bytes = ::core::slice::from_raw_parts(value as *const u8, value_len);
    let Some(u) = utf8_to_utf16_status(bytes, &raw mut (*dfo).err.code) else {
        check_status(
            dfo_intern(dfo),
            b"Error converting pattern to UTF-16\0",
            return_value,
        );
        return;
    };
    udat_applyPattern((*dfo).udatf, 0, u.as_ptr(), u.len() as i32);
    if check_status(
        dfo_intern(dfo),
        b"Error setting symbol value\0",
        return_value,
    ) {
        return;
    }
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_datefmt_get_locale(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut loc_type: i64 = 0; // ULOC_ACTUAL_LOCALE
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"O|l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        IntlDateFormatter_ce_ptr.get(),
        &raw mut loc_type,
    ) == FAILURE
    {
        return;
    }
    let dfo = dfo_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(dfo.is_null()) {
        return;
    }
    // Upstream passes the PHP ULOC_* value straight to
    // udat_getLocaleByType.
    let loc = udat_getLocaleByType((*dfo).udatf, loc_type as i32, &raw mut (*dfo).err.code);
    if check_status(dfo_intern(dfo), b"Error getting locale\0", return_value) {
        return;
    }
    if php_zend_type_core::ptr_is_absent(loc.is_null()) {
        retval_bool(&mut *(return_value), false);
        return;
    }
    retval_stringl(return_value, loc, libc_strlen(loc));
    }
}
#[no_mangle]

pub fn zif_datefmt_is_lenient(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let dfo = noarg_fetch(execute_data);
    if php_zend_type_core::ptr_is_absent(dfo.is_null()) {
        return;
    }
    retval_bool(&mut *(return_value), udat_isLenient((*dfo).udatf) != 0);
    }
}
#[no_mangle]

pub fn zif_datefmt_set_lenient(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut is_lenient = false;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Ob\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        IntlDateFormatter_ce_ptr.get(),
        &raw mut is_lenient,
    ) == FAILURE
    {
        return;
    }
    let dfo = dfo_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(dfo.is_null()) {
        return;
    }
    udat_setLenient((*dfo).udatf, is_lenient as i8);
    }
}
#[no_mangle]

pub fn zif_datefmt_get_timezone_id(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let dfo = noarg_fetch(execute_data);
    if php_zend_type_core::ptr_is_absent(dfo.is_null()) {
        return;
    }
    let cal = udat_getCalendar((*dfo).udatf);
    let id = if php_zend_type_core::ptr_is_absent(cal.is_null()) {
        String::new()
    } else {
        cal_zone_id(cal as *mut UCalendar)
    };
    let Some(u) = utf8_to_utf16_status(id.as_bytes(), &raw mut (*dfo).err.code) else {
        check_status(
            dfo_intern(dfo),
            b"Could not convert time zone id to UTF-8\0",
            return_value,
        );
        return;
    };
    if check_status(
        dfo_intern(dfo),
        b"Could not convert time zone id to UTF-8\0",
        return_value,
    ) {
        return;
    }
    retval_utf16(return_value, &u, &raw mut (*dfo).err);
    }
}
#[no_mangle]

pub fn zif_datefmt_get_timezone(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let dfo = noarg_fetch(execute_data);
    if php_zend_type_core::ptr_is_absent(dfo.is_null()) {
        return;
    }
    let cal = udat_getCalendar((*dfo).udatf);
    let id = if php_zend_type_core::ptr_is_absent(cal.is_null()) {
        String::new()
    } else {
        cal_zone_id(cal as *mut UCalendar)
    };
    timezone_object_construct(id, return_value);
    }
}

fn set_timezone_impl(
    dfo: *mut dateformatter_object_layout,
    timezone_object: *mut ::core::ffi::c_void,
    timezone_string: *mut zend_string,
    return_value: *mut zval,
) {
    unsafe {
    let Some(zone_id) =
        process_timezone_argument(timezone_object, timezone_string, &raw mut (*dfo).err)
    else {
        retval_bool(&mut *(return_value), false);
        return;
    };
    let cal = udat_getCalendar((*dfo).udatf);
    if php_zend_type_core::ptr_is_present(cal.is_null()) {
        let mut status: UErrorCode = U_ZERO_ERROR;
        let clone = ucal_clone(cal, &raw mut status);
        if php_zend_type_core::ptr_is_present(clone.is_null()) {
            set_cal_zone(clone, &zone_id);
            udat_setCalendar((*dfo).udatf, clone);
            ucal_close(clone);
        }
    }
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_datefmt_set_timezone(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut timezone_z: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Oz\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        IntlDateFormatter_ce_ptr.get(),
        &raw mut timezone_z,
    ) == FAILURE
    {
        return;
    }
    let dfo = dfo_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(dfo.is_null()) {
        return;
    }
    let Some((tz_obj, tz_str)) = timezone_arg(execute_data, timezone_z, 2) else {
        return;
    };
    set_timezone_impl(dfo, tz_obj, tz_str, return_value);
    }
}

pub fn zim_IntlDateFormatter_setTimeZone(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut timezone_z: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"z\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut timezone_z,
    ) == FAILURE
    {
        return;
    }
    let this = this_ptr(execute_data);
    let dfo = dfo_fetch_constructed(this);
    if php_zend_type_core::ptr_is_absent(dfo.is_null()) {
        return;
    }
    let Some((tz_obj, tz_str)) = timezone_arg(execute_data, timezone_z, 1) else {
        return;
    };
    set_timezone_impl(dfo, tz_obj, tz_str, return_value);
    }
}
#[no_mangle]

pub fn zif_datefmt_get_calendar(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let dfo = noarg_fetch(execute_data);
    if php_zend_type_core::ptr_is_absent(dfo.is_null()) {
        return;
    }
    if (*dfo).calendar == -1 {
        retval_bool(&mut *(return_value), false);
        return;
    }
    retval_long(&mut *(return_value), (*dfo).calendar as i64);
    }
}
#[no_mangle]

pub fn zif_datefmt_get_calendar_object(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let dfo = noarg_fetch(execute_data);
    if php_zend_type_core::ptr_is_absent(dfo.is_null()) {
        return;
    }
    let cal = udat_getCalendar((*dfo).udatf);
    if php_zend_type_core::ptr_is_absent(cal.is_null()) {
        retval_null(&mut *(return_value));
        return;
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    let clone = ucal_clone(cal, &raw mut status);
    if php_zend_type_core::ptr_is_absent(clone.is_null()) {
        intl_errors_set(
            &raw mut (*dfo).err,
            U_MEMORY_ALLOCATION_ERROR,
            b"Out of memory when cloning calendar\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    calendar_object_create(return_value, clone);
    }
}
#[no_mangle]

pub fn zif_datefmt_set_calendar(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    reset_global_error();
    let this = this_ptr(execute_data);
    let (object, calendar_z, pos) = if php_zend_type_core::ptr_is_present(this.is_null()) {
        let mut calendar_z: *mut zval = ::core::ptr::null_mut();
        if zend_parse_parameters(
            num_args(execute_data),
            b"z\0".as_ptr() as *const ::core::ffi::c_char,
            &raw mut calendar_z,
        ) == FAILURE
        {
            return;
        }
        (this, calendar_z, 1u32)
    } else {
        let mut object: *mut zval = ::core::ptr::null_mut();
        let mut calendar_z: *mut zval = ::core::ptr::null_mut();
        if zend_parse_method_parameters(
            num_args(execute_data),
            this,
            b"Oz\0".as_ptr() as *const ::core::ffi::c_char,
            &raw mut object,
            IntlDateFormatter_ce_ptr.get(),
            &raw mut calendar_z,
        ) == FAILURE
        {
            return;
        }
        (object, calendar_z, 2u32)
    };
    let dfo = dfo_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(dfo.is_null()) {
        return;
    }
    let Some((calendar_obj, calendar_long, calendar_is_null)) = calendar_arg(calendar_z, pos)
    else {
        return;
    };
    let locale = if php_zend_type_core::ptr_is_absent((*dfo).requested_locale.is_null()) {
        intl_locale_get_default()
    } else {
        (*dfo).requested_locale as *const ::core::ffi::c_char
    };
    let owned = calendar_is_null || php_zend_type_core::ptr_is_absent(calendar_obj.is_null());
    let old_zone = if owned {
        let cal = udat_getCalendar((*dfo).udatf);
        if php_zend_type_core::ptr_is_absent(cal.is_null()) {
            None
        } else {
            Some(cal_zone_id(cal as *mut UCalendar))
        }
    } else {
        None
    };
    let Some((cal, cal_type, _)) = process_calendar_arg(
        calendar_obj,
        calendar_long,
        calendar_is_null,
        locale,
        &raw mut (*dfo).err,
        old_zone.as_deref(),
    ) else {
        retval_bool(&mut *(return_value), false);
        return;
    };
    udat_setCalendar((*dfo).udatf, cal);
    ucal_close(cal);
    (*dfo).calendar = cal_type as i32;
    retval_bool(&mut *(return_value), true);
    }
}

// ---- format ----

fn internal_format(
    dfo: *mut dateformatter_object_layout,
    timestamp: f64,
    return_value: *mut zval,
) {
    unsafe {
    let mut needed = udat_format(
        (*dfo).udatf,
        timestamp,
        ::core::ptr::null_mut(),
        0,
        ::core::ptr::null_mut(),
        &raw mut (*dfo).err.code,
    );
    let mut buf: Vec<u16> = Vec::new();
    if (*dfo).err.code == U_BUFFER_OVERFLOW_ERROR {
        (*dfo).err.code = U_ZERO_ERROR;
        buf = vec![0u16; needed.max(0) as usize];
        needed = udat_format(
            (*dfo).udatf,
            timestamp,
            buf.as_mut_ptr(),
            buf.len() as i32,
            ::core::ptr::null_mut(),
            &raw mut (*dfo).err.code,
        );
    }
    if check_status(dfo_intern(dfo), b"Date formatting failed\0", return_value) {
        return;
    }
    let n = needed.max(0).min(buf.len() as i32) as usize;
    retval_utf16(return_value, &buf[..n], &raw mut (*dfo).err);
    }
}

fn arr_ele(
    dfo: *mut dateformatter_object_layout,
    hash: *const zend_array,
    key: &[u8],
) -> i32 {
    unsafe {
    if php_zend_type_core::value_is_positive((*dfo).err.code) {
        return 0;
    }
    let ele = zend_hash_str_find_deref(
        hash,
        key.as_ptr() as *const ::core::ffi::c_char,
        key.len() - 1,
    );
    if php_zend_type_core::ptr_is_absent(ele.is_null()) {
        return 0;
    }
    if (*ele).u1 & 0xff != IS_LONG {
        let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        zend_spprintf(
            &raw mut msg,
            0,
            b"parameter array contains a non-integer element for key '%s'\0".as_ptr()
                as *const ::core::ffi::c_char,
            key.as_ptr() as *const ::core::ffi::c_char,
        );
        intl_errors_set(&raw mut (*dfo).err, U_ILLEGAL_ARGUMENT_ERROR, msg);
        _efree(msg as *mut ::core::ffi::c_void);
        return 0;
    }
    let v = (*ele).value.lval;
    if !crate::intl_core::int32_arg_valid(v) {
        let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        zend_spprintf(
            &raw mut msg,
            0,
            b"value %lld is out of bounds for a 32-bit integer in key '%s'\0".as_ptr()
                as *const ::core::ffi::c_char,
            v,
            key.as_ptr() as *const ::core::ffi::c_char,
        );
        intl_errors_set(&raw mut (*dfo).err, U_ILLEGAL_ARGUMENT_ERROR, msg);
        _efree(msg as *mut ::core::ffi::c_void);
        return 0;
    }
    v as i32
    }
}
#[no_mangle]

pub fn zif_datefmt_format(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut zarg: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Oz\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        IntlDateFormatter_ce_ptr.get(),
        &raw mut zarg,
    ) == FAILURE
    {
        return;
    }
    let dfo = dfo_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(dfo.is_null()) {
        return;
    }
    let z = zval_deref(zarg);
    let timestamp = if (*z).u1 & 0xff == IS_ARRAY {
        let hash = (*z).value.arr;
        if php_zend_type_core::ptr_is_absent(hash.is_null()) || zend_hash_num_elements(&*(hash)) == 0 {
            retval_bool(&mut *(return_value), false);
            return;
        }
        let year = arr_ele(dfo, hash, b"tm_year\0") + 1900;
        let month = arr_ele(dfo, hash, b"tm_mon\0");
        let hour = arr_ele(dfo, hash, b"tm_hour\0");
        let minute = arr_ele(dfo, hash, b"tm_min\0");
        let second = arr_ele(dfo, hash, b"tm_sec\0");
        let mday = arr_ele(dfo, hash, b"tm_mday\0");
        let mut status: UErrorCode = U_ZERO_ERROR;
        let pcal = ucal_clone(udat_getCalendar((*dfo).udatf), &raw mut status);
        if status != U_ZERO_ERROR || php_zend_type_core::ptr_is_absent(pcal.is_null()) {
            (*dfo).err.code = status;
            intl_errors_set(
                &raw mut (*dfo).err,
                status,
                b"error cloning calendar\0".as_ptr() as *const ::core::ffi::c_char,
            );
            retval_bool(&mut *(return_value), false);
            return;
        }
        ucal_setDateTime(
            pcal,
            year,
            month,
            mday,
            hour,
            minute,
            second,
            &raw mut (*dfo).err.code,
        );
        let result = ucal_getMillis(pcal, &raw mut (*dfo).err.code);
        ucal_close(pcal);
        if check_status(dfo_intern(dfo), b"date formatting failed\0", return_value) {
            return;
        }
        result
    } else {
        let ts = zval_to_millis(zarg, &raw mut (*dfo).err);
        if php_zend_type_core::value_is_positive((*dfo).err.code) {
            retval_bool(&mut *(return_value), false);
            return;
        }
        ts
    };
    internal_format(dfo, timestamp, return_value);
    }
}

// ---- formatObject ----

fn valid_format_style(v: i64) -> bool {
    matches!(v, -1 | 0 | 1 | 2 | 3 | 128 | 129 | 130 | 131)
}
#[no_mangle]

pub fn zif_datefmt_format_object(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut format: *mut zval = ::core::ptr::null_mut();
    let mut locale_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut locale_len: usize = 0;
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"o|zs!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        &raw mut format,
        &raw mut locale_str,
        &raw mut locale_len,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::ptr_is_absent(locale_str.is_null()) {
        locale_str = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    let mut pattern = false;
    let mut date_style: i64 = 2; // kDefault == MEDIUM
    let mut time_style: i64 = 2;
    if php_zend_type_core::ptr_is_present(format.is_null()) && (*format).u1 & 0xff != IS_NULL {
        let f = zval_deref(format);
        if (*f).u1 & 0xff == IS_ARRAY {
            let ht = (*f).value.arr;
            if zend_hash_num_elements(&*(ht)) != 2 {
                intl_error_set(
                    ::core::ptr::null_mut(),
                    U_ILLEGAL_ARGUMENT_ERROR,
                    b"bad format; if array, it must have two elements\0".as_ptr()
                        as *const ::core::ffi::c_char,
                );
                retval_bool(&mut *(return_value), false);
                return;
            }
            let mut idx = 0u32;
            let mut bad: Option<&[u8]> = None;
            hash_foreach_key_val(ht, |_, _, z| {
                let z = zval_deref(z);
                if (*z).u1 & 0xff != IS_LONG || !valid_format_style((*z).value.lval) {
                    bad = Some(if php_zend_type_core::value_is_zero(idx) {
                        &b"bad format; the date format (first element of the array) is not valid\0"[..]
                    } else {
                        &b"bad format; the time format (second element of the array) is not valid\0"[..]
                    });
                    return false;
                }
                if php_zend_type_core::value_is_zero(idx) {
                    date_style = (*z).value.lval;
                } else {
                    time_style = (*z).value.lval;
                }
                idx += 1;
                true
            });
            if let Some(msg) = bad {
                intl_error_set(
                    ::core::ptr::null_mut(),
                    U_ILLEGAL_ARGUMENT_ERROR,
                    msg.as_ptr() as *const ::core::ffi::c_char,
                );
                retval_bool(&mut *(return_value), false);
                return;
            }
        } else if (*f).u1 & 0xff == IS_LONG {
            if !valid_format_style((*f).value.lval) {
                intl_error_set(
                    ::core::ptr::null_mut(),
                    U_ILLEGAL_ARGUMENT_ERROR,
                    b"the date/time format type is invalid\0".as_ptr()
                        as *const ::core::ffi::c_char,
                );
                retval_bool(&mut *(return_value), false);
                return;
            }
            date_style = (*f).value.lval;
            time_style = (*f).value.lval;
        } else {
            if !try_convert_to_string(format) {
                return;
            }
            let s = (*format).value.str_0;
            if zstr_len(s) == 0 {
                intl_error_set(
                    ::core::ptr::null_mut(),
                    U_ILLEGAL_ARGUMENT_ERROR,
                    b"the format is empty\0".as_ptr() as *const ::core::ffi::c_char,
                );
                retval_bool(&mut *(return_value), false);
                return;
            }
            pattern = true;
        }
    }
    if time_style != -1 {
        time_style &= !128;
    }
    // Locale bogus check (C API approximation, as in ctor)
    let iso3 = uloc_getISO3Language(locale_str);
    if libc_strlen(locale_str) > 1 && (php_zend_type_core::ptr_is_absent(iso3.is_null()) || *iso3 == 0) {
        intl_error_set(
            ::core::ptr::null_mut(),
            U_ILLEGAL_ARGUMENT_ERROR,
            b"invalid locale\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    let obj = obj_of_zval(object);
    let ce = ce_of_object(obj);
    let (date, cal): (f64, *mut UCalendar) =
        if instanceof_ce(ce, calendar_ce()) {
            let co = cal_fetch_no_reset(object);
            if php_zend_type_core::ptr_is_absent((*co).handle.is_null()) {
                intl_error_set(
                    ::core::ptr::null_mut(),
                    U_ILLEGAL_ARGUMENT_ERROR,
                    b"bad IntlCalendar instance: not initialized properly\0".as_ptr()
                        as *const ::core::ffi::c_char,
                );
                retval_bool(&mut *(return_value), false);
                return;
            }
            let mut status: UErrorCode = U_ZERO_ERROR;
            let millis = ucal_getMillis(cal_handle(co), &raw mut status);
            if php_zend_type_core::value_is_positive(status) {
                intl_error_set(
                    ::core::ptr::null_mut(),
                    status,
                    b"error obtaining instant from IntlCalendar\0".as_ptr()
                        as *const ::core::ffi::c_char,
                );
                retval_bool(&mut *(return_value), false);
                return;
            }
            let clone = ucal_clone(cal_handle(co), &raw mut status);
            (millis, clone)
        } else if instanceof_ce(ce, php_date_get_interface_ce()) {
            let Some((millis, zone_id)) =
                datetime_decompose(obj, ::core::ptr::null_mut(), true)
            else {
                retval_bool(&mut *(return_value), false);
                return;
            };
            let mut status: UErrorCode = U_ZERO_ERROR;
            let cal = open_calendar(&zone_id, locale_str, 1, &raw mut status);
            if php_zend_type_core::value_is_positive(status) || php_zend_type_core::ptr_is_absent(cal.is_null()) {
                intl_error_set(
                    ::core::ptr::null_mut(),
                    status,
                    b"could not create GregorianCalendar\0".as_ptr()
                        as *const ::core::ffi::c_char,
                );
                retval_bool(&mut *(return_value), false);
                return;
            }
            (millis, cal)
        } else {
            intl_error_set(
                ::core::ptr::null_mut(),
                U_ILLEGAL_ARGUMENT_ERROR,
                b"the passed object must be an instance of either IntlCalendar or DateTimeInterface\0"
                    .as_ptr() as *const ::core::ffi::c_char,
            );
            retval_bool(&mut *(return_value), false);
            return;
        };
    let mut status: UErrorCode = U_ZERO_ERROR;
    let df = if pattern {
        let s = (*format).value.str_0;
        let bytes = ::core::slice::from_raw_parts(zstr_val(s) as *const u8, zstr_len(s));
        let u = utf8_to_utf16_status(bytes, &raw mut status).unwrap_or_default();
        let df = udat_open(
            -2,
            -2,
            locale_str,
            ::core::ptr::null(),
            0,
            u.as_ptr(),
            u.len() as i32,
            &raw mut status,
        );
        if php_zend_type_core::value_is_positive(status) || php_zend_type_core::ptr_is_absent(df.is_null()) {
            intl_error_set(
                ::core::ptr::null_mut(),
                status,
                b"could not create SimpleDateFormat\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(cal.is_null()) {
                ucal_close(cal);
            }
            retval_bool(&mut *(return_value), false);
            return;
        }
        df
    } else {
        let df = udat_open(
            time_style as i32,
            date_style as i32,
            locale_str,
            ::core::ptr::null(),
            0,
            ::core::ptr::null(),
            0,
            &raw mut status,
        );
        if php_zend_type_core::ptr_is_absent(df.is_null()) {
            intl_error_set(
                ::core::ptr::null_mut(),
                status,
                b"could not create DateFormat\0".as_ptr() as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(cal.is_null()) {
                ucal_close(cal);
            }
            retval_bool(&mut *(return_value), false);
            return;
        }
        df
    };
    if php_zend_type_core::ptr_is_present(cal.is_null()) {
        udat_setCalendar(df, cal);
        ucal_close(cal);
    }
    // format + convert, global-error flavor
    let mut needed = udat_format(
        df,
        date,
        ::core::ptr::null_mut(),
        0,
        ::core::ptr::null_mut(),
        &raw mut status,
    );
    let mut buf: Vec<u16> = Vec::new();
    if status == U_BUFFER_OVERFLOW_ERROR {
        status = U_ZERO_ERROR;
        buf = vec![0u16; needed.max(0) as usize];
        needed = udat_format(
            df,
            date,
            buf.as_mut_ptr(),
            buf.len() as i32,
            ::core::ptr::null_mut(),
            &raw mut status,
        );
    }
    udat_close(df);
    let n = needed.max(0).min(buf.len() as i32) as usize;
    let u8str = intl_convert_utf16_to_utf8(buf.as_ptr(), n as i32, &raw mut status);
    if php_zend_type_core::ptr_is_absent(u8str.is_null()) || php_zend_type_core::value_is_positive(status) {
        intl_error_set(
            ::core::ptr::null_mut(),
            status,
            b"error converting result to UTF-8\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    retval_str(return_value, u8str);
    }
}

// ---- parse ----

/// intl_convert_utf8_offset_to_utf16
fn utf8_offset_to_utf16(
    text: &[u8],
    parse_pos: &mut i32,
    status: *mut UErrorCode,
) -> bool {
    unsafe {
    let off = *parse_pos;
    if php_zend_type_core::value_is_negative(off) {
        return true; // -1: parse whole string
    }
    let off = off as usize;
    if off > text.len() {
        *status = U_ILLEGAL_ARGUMENT_ERROR;
        return false;
    }
    match utf8_to_utf16_status(&text[..off], status) {
        Some(u) => {
            *parse_pos = u.len() as i32;
            true
        }
        None => false,
    }
    }
}

/// intl_convert_utf16_offset_to_utf8
fn utf16_offset_to_utf8(text_u: &[u16], parse_pos: i32) -> i32 {
    if php_zend_type_core::value_is_negative(parse_pos) {
        return parse_pos;
    }
    let mut parse_pos = parse_pos;
    if php_zend_type_core::value_is_positive(parse_pos)
        && (parse_pos as usize) < text_u.len()
        && (0xD800..0xDC00).contains(&text_u[parse_pos as usize - 1])
        && (0xDC00..0xE000).contains(&text_u[parse_pos as usize])
    {
        parse_pos -= 1;
    }
    let n = (parse_pos as usize).min(text_u.len());
    let s = String::from_utf16_lossy(&text_u[..n]);
    s.len() as i32
}

fn internal_parse_to_timestamp(
    dfo: *mut dateformatter_object_layout,
    text: &[u8],
    parse_pos: Option<&mut i32>,
    update_calendar: bool,
    return_value: *mut zval,
) {
    unsafe {
    let Some(text_u) = utf8_to_utf16_status(text, &raw mut (*dfo).err.code) else {
        check_status(
            dfo_intern(dfo),
            b"Error converting timezone to UTF-16\0",
            return_value,
        );
        return;
    };
    let mut pos: i32 = parse_pos.as_deref().copied().unwrap_or(-1);
    if parse_pos.is_some()
        && !utf8_offset_to_utf16(text, &mut pos, &raw mut (*dfo).err.code)
    {
        check_status(dfo_intern(dfo), b"Invalid UTF-8 offset\0", return_value);
        return;
    }
    let timestamp = if update_calendar {
        let cal = udat_getCalendar((*dfo).udatf) as *mut UCalendar;
        udat_parseCalendar(
            (*dfo).udatf,
            cal,
            text_u.as_ptr(),
            text_u.len() as i32,
            if parse_pos.is_some() {
                &raw mut pos
            } else {
                ::core::ptr::null_mut()
            },
            &raw mut (*dfo).err.code,
        );
        if parse_pos.is_some() {
            pos = utf16_offset_to_utf8(&text_u, pos);
        }
        if check_status(
            dfo_intern(dfo),
            b"Calendar parsing failed\0",
            return_value,
        ) {
            if let Some(pp) = parse_pos {
                *pp = pos;
            }
            return;
        }
        ucal_getMillis(cal, &raw mut (*dfo).err.code)
    } else {
        let ts = udat_parse(
            (*dfo).udatf,
            text_u.as_ptr(),
            text_u.len() as i32,
            if parse_pos.is_some() {
                &raw mut pos
            } else {
                ::core::ptr::null_mut()
            },
            &raw mut (*dfo).err.code,
        );
        if parse_pos.is_some() {
            pos = utf16_offset_to_utf8(&text_u, pos);
        }
        ts
    };
    if let Some(pp) = parse_pos {
        *pp = pos;
    }
    if check_status(dfo_intern(dfo), b"Date parsing failed\0", return_value) {
        return;
    }
    let result = timestamp / 1000.0;
    if result > i64::MAX as f64 || result < i64::MIN as f64 {
        retval_double(&mut *(return_value), if result < 0.0 {
                result.ceil()
            } else {
                result.floor()
            },);
    } else {
        retval_long(&mut *(return_value), result as i64);
    }
    }
}

fn parse_common(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
    update_calendar: bool,
    localtime: bool,
    offset_override: Option<i64>,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut text: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut text_len: usize = 0;
    let mut z_parse_pos: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Os|z!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        IntlDateFormatter_ce_ptr.get(),
        &raw mut text,
        &raw mut text_len,
        &raw mut z_parse_pos,
    ) == FAILURE
    {
        return;
    }
    let dfo = dfo_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(dfo.is_null()) {
        return;
    }
    let mut parse_pos: i32 = -1;
    if php_zend_type_core::ptr_is_present(z_parse_pos.is_null()) {
        let tmp = zval_deref(z_parse_pos);
        let long_pos = offset_override.unwrap_or_else(|| zval_get_long(tmp));
        if !crate::intl_core::int32_arg_valid(long_pos) {
            intl_error_set_code(::core::ptr::null_mut(), U_ILLEGAL_ARGUMENT_ERROR);
            intl_error_set_custom_msg(
                ::core::ptr::null_mut(),
                b"String index is out of valid range.\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            retval_bool(&mut *(return_value), false);
            return;
        }
        parse_pos = long_pos as i32;
        if (parse_pos as i64) < 0 || parse_pos as usize > text_len {
            // upstream: (size_t)parse_pos > text_len, so
            // negatives (incl. -1 here) also fail
            if !(update_calendar && parse_pos == -1) {
                retval_bool(&mut *(return_value), false);
                return;
            }
        }
    }
    let bytes = ::core::slice::from_raw_parts(text as *const u8, text_len);
    if localtime {
        internal_parse_to_localtime(
            dfo,
            bytes,
            if php_zend_type_core::ptr_is_absent(z_parse_pos.is_null()) {
                None
            } else {
                Some(&mut parse_pos)
            },
            return_value,
        );
    } else {
        internal_parse_to_timestamp(
            dfo,
            bytes,
            if php_zend_type_core::ptr_is_absent(z_parse_pos.is_null()) {
                None
            } else {
                Some(&mut parse_pos)
            },
            update_calendar,
            return_value,
        );
    }
    if php_zend_type_core::ptr_is_present(z_parse_pos.is_null()) {
        try_assign_ref_long(z_parse_pos, parse_pos as i64);
    }
    }
}
#[no_mangle]

pub fn zif_datefmt_parse(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    parse_common(execute_data, return_value, false, false, None);
    }
}

pub fn zim_IntlDateFormatter_parseToCalendar(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    // Method-only; offset via zval_try_get_long semantics
    // (upstream dateformat_parse.c): numeric strings and
    // bools convert, non-numeric gives TypeError at argument
    // 2, a float too large warns and converts to 0.
    let mut offset_override: Option<i64> = None;
    if num_args(execute_data) >= 2 {
        let mut args = [zval {
            value: zend_value { lval: 0 },
            u1: IS_UNDEF,
            u2: 0,
        }; 2];
        if zend_get_parameters_array_ex(2, args.as_mut_ptr()) == SUCCESS {
            let off = zval_deref(&raw mut args[1]);
            if (*off).u1 & 0xff != IS_NULL {
                let mut failed = false;
                let v = zval_try_get_long(off, &raw mut failed);
                if failed {
                    zend_argument_type_error(
                        2,
                        b"must be of type int, %s given\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        zend_zval_value_name(off),
                    );
                    return;
                }
                if !eg_exception().is_null() {
                    return;
                }
                offset_override = Some(v);
            }
        }
    }
    parse_common(execute_data, return_value, true, false, offset_override);
    }
}

fn internal_parse_to_localtime(
    dfo: *mut dateformatter_object_layout,
    text: &[u8],
    parse_pos: Option<&mut i32>,
    return_value: *mut zval,
) {
    unsafe {
    let Some(text_u) = utf8_to_utf16_status(text, &raw mut (*dfo).err.code) else {
        check_status(
            dfo_intern(dfo),
            b"Error converting timezone to UTF-16\0",
            return_value,
        );
        return;
    };
    let mut pos: i32 = parse_pos.as_deref().copied().unwrap_or(-1);
    if parse_pos.is_some()
        && !utf8_offset_to_utf16(text, &mut pos, &raw mut (*dfo).err.code)
    {
        check_status(dfo_intern(dfo), b"Invalid UTF-8 offset\0", return_value);
        return;
    }
    let cal = udat_getCalendar((*dfo).udatf) as *mut UCalendar;
    udat_parseCalendar(
        (*dfo).udatf,
        cal,
        text_u.as_ptr(),
        text_u.len() as i32,
        if parse_pos.is_some() {
            &raw mut pos
        } else {
            ::core::ptr::null_mut()
        },
        &raw mut (*dfo).err.code,
    );
    if parse_pos.is_some() {
        pos = utf16_offset_to_utf8(&text_u, pos);
    }
    if let Some(pp) = parse_pos {
        *pp = pos;
    }
    if check_status(dfo_intern(dfo), b"Date parsing failed\0", return_value) {
        return;
    }
    array_init(return_value);
    // UCAL_SECOND=13 MINUTE=12 HOUR_OF_DAY=11 YEAR=1
    // DAY_OF_MONTH=5 DAY_OF_WEEK=7 DAY_OF_YEAR=6 MONTH=2
    for (field, key) in [
        (13i32, &b"tm_sec\0"[..]),
        (12, b"tm_min\0"),
        (11, b"tm_hour\0"),
        (1, b"tm_year\0"),
        (5, b"tm_mday\0"),
        (7, b"tm_wday\0"),
        (6, b"tm_yday\0"),
        (2, b"tm_mon\0"),
    ] {
        let v = ucal_get(cal, field, &raw mut (*dfo).err.code);
        if check_status(
            dfo_intern(dfo),
            b"Date parsing - localtime failed : could not get a field from calendar\0",
            return_value,
        ) {
            return;
        }
        let v = if key == b"tm_year\0" {
            v as i64 - 1900
        } else if key == b"tm_wday\0" {
            v as i64 - 1
        } else {
            v as i64
        };
        add_assoc_long_ex(
            return_value,
            key.as_ptr() as *const ::core::ffi::c_char,
            key.len() - 1,
            v,
        );
    }
    let is_dst = ucal_inDaylightTime(cal, &raw mut (*dfo).err.code);
    if check_status(
        dfo_intern(dfo),
        b"Date parsing - localtime failed : while checking if currently in DST.\0",
        return_value,
    ) {
        return;
    }
    add_assoc_long_ex(
        return_value,
        b"tm_isdst\0".as_ptr() as *const ::core::ffi::c_char,
        8,
        (php_zend_type_core::value_is_one(is_dst)) as i64,
    );
    }
}
#[no_mangle]

pub fn zif_datefmt_localtime(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    parse_common(execute_data, return_value, false, true, None);
    }
}

// ---- error code/message (no constructed check) ----
#[no_mangle]

pub fn zif_datefmt_get_error_code(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"O\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        IntlDateFormatter_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let dfo = dfo_fetch_no_reset(object);
    retval_long(&mut *(return_value), (*dfo).err.code as i64);
    }
}
#[no_mangle]

pub fn zif_datefmt_get_error_message(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"O\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        IntlDateFormatter_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let dfo = dfo_fetch_no_reset(object);
    let message = intl_error_get_message(&raw mut (*dfo).err);
    retval_str(return_value, message);
    }
}
