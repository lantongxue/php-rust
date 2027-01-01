// Round 522 stage 5: IntlCalendar + IntlGregorianCalendar hand
// translation (upstream calendar/calendar_class.cpp,
// calendar/calendar_methods.cpp,
// calendar/gregoriancalendar_methods.cpp are C++ binding ICU
// Calendar/GregorianCalendar; translated to Rust binding the
// ICU 74 C API ucal_*). Gregorian calendars are UCalendars
// opened with UCAL_GREGORIAN / @calendar=gregorian locale, so
// ucal_setGregorianChange operates on a real GregorianCalendar.

use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;
use crate::ext_intl_stage4_common::*;
use crate::ext_intl_stage5_arginfo::*;
use crate::ext_intl_stage5_common::*;
use crate::ext_intl_stage5_handlers::{
    intl_iterator_from_strings, timezone_object_construct,
};

pub static Calendar_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());
pub static GregorianCalendar_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());

pub fn calendar_ce() -> *mut zend_class_entry {
    unsafe {
    Calendar_ce_ptr.get()
    }
}

static CALENDAR_HANDLERS: php_zend_helpers::SyncCell<zend_object_handlers> = php_zend_helpers::SyncCell::new(zend_object_handlers {
    offset: 0,
    _pad: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    rest: [::core::ptr::null_mut(); 22],
});

pub fn cal_fetch_no_reset(object: *mut zval) -> *mut intl_object_layout {
    unsafe {
    (obj_of_zval(object) as *mut u8).sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout
    }
}
fn cal_fetch(object: *mut zval) -> *mut intl_object_layout {
    unsafe {
    let co = cal_fetch_no_reset(object);
    intl_error_reset(&raw mut (*co).err as *mut intl_error);
    co
    }
}
/// CALENDAR_METHOD_FETCH_OBJECT
fn cal_fetch_constructed(object: *mut zval) -> *mut intl_object_layout {
    unsafe {
    let co = cal_fetch(object);
    if php_zend_type_core::ptr_is_absent((*co).handle.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Found unconstructed IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut();
    }
    co
    }
}
pub fn cal_handle(co: *mut intl_object_layout) -> *mut UCalendar {
    unsafe {
    (*co).handle as *mut UCalendar
    }
}
pub fn cal_zone_id(cal: *mut UCalendar) -> String {
    unsafe {
    let mut status: UErrorCode = U_ZERO_ERROR;
    let out = icu_utf16_call(
        |buf, cap, st| ucal_getTimeZoneID(cal, buf, cap, st),
        &raw mut status,
    );
    utf16_to_string(&out)
    }
}
pub fn cal_type(cal: *mut UCalendar) -> String {
    unsafe {
    let mut status: UErrorCode = U_ZERO_ERROR;
    let t = ucal_getType(cal, &raw mut status);
    if php_zend_type_core::ptr_is_absent(t.is_null()) {
        String::new()
    } else {
        String::from_utf8_lossy(::core::slice::from_raw_parts(
            t as *const u8,
            libc_strlen(t),
        ))
        .into_owned()
    }
    }
}

/// calendar_object_create: GregorianCalendar subclass when the
/// calendar type is gregorian (upstream classId check).
pub fn calendar_object_create(object: *mut zval, cal: *mut UCalendar) {
    unsafe {
    let ce = if cal_type(cal) == "gregorian" {
        GregorianCalendar_ce_ptr.get()
    } else {
        Calendar_ce_ptr.get()
    };
    object_init_ex(object, ce);
    let co = cal_fetch_no_reset(object);
    (*co).handle = cal as *mut ::core::ffi::c_void;
    }
}

fn calendar_free_obj(object: *mut ::core::ffi::c_void) {
    unsafe {
    let co = (object as *mut u8).sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
    if php_zend_type_core::ptr_is_present((*co).handle.is_null()) {
        ucal_close((*co).handle as *mut UCalendar);
        (*co).handle = ::core::ptr::null_mut();
    }
    intl_error_reset(&raw mut (*co).err as *mut intl_error);
    zend_object_std_dtor(object);
    }
}
fn calendar_create_object(
    ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let obj = alloc_object(INTL_OBJECT_SIZE, INTL_OBJECT_ZO_OFFSET, ce);
    let co = obj as *mut intl_object_layout;
    intl_error_init(&raw mut (*co).err);
    (*co).handle = ::core::ptr::null_mut();
    let zo = obj.add(INTL_OBJECT_ZO_OFFSET);
    set_handlers(zo, (CALENDAR_HANDLERS.as_ptr() as *const _));
    zo as *mut ::core::ffi::c_void
    }
}
fn calendar_clone_obj(
    object: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let co_orig = (object as *mut u8).sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
    let ce = ce_of_object(object);
    let ret_val = calendar_create_object(ce);
    let co_new = (ret_val as *mut u8).sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
    zend_objects_clone_members(ret_val, object);
    if php_zend_type_core::ptr_is_present((*co_orig).handle.is_null()) {
        let mut status: UErrorCode = U_ZERO_ERROR;
        let new_cal = ucal_clone((*co_orig).handle as *mut UCalendar, &raw mut status);
        if php_zend_type_core::ptr_is_absent(new_cal.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut(),
                b"Failed to clone IntlCalendar\0".as_ptr() as *const ::core::ffi::c_char,
            );
        } else {
            (*co_new).handle = new_cal as *mut ::core::ffi::c_void;
        }
    } else {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Cannot clone uninitialized IntlCalendar\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
    }
    ret_val
    }
}

extern "C" fn calendar_get_debug_info(
    object: *mut ::core::ffi::c_void,
    is_temp: *mut i32,
) -> *mut zend_array {
    unsafe {
    *is_temp = 1;
    let debug_info = _zend_new_array(8);
    let co = (object as *mut u8).sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
    let mut zv = zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    };
    if php_zend_type_core::ptr_is_absent((*co).handle.is_null()) {
        retval_bool(&mut zv, false);
        zend_hash_str_update(
            debug_info,
            b"valid\0".as_ptr() as *const ::core::ffi::c_char,
            5,
            &raw mut zv,
        );
        return debug_info;
    }
    let cal = cal_handle(co);
    retval_bool(&mut zv, true);
    zend_hash_str_update(
        debug_info,
        b"valid\0".as_ptr() as *const ::core::ffi::c_char,
        5,
        &raw mut zv,
    );
    let type_ = cal_type(cal);
    retval_stringl(
        &raw mut zv,
        type_.as_ptr() as *const ::core::ffi::c_char,
        type_.len(),
    );
    zend_hash_str_update(
        debug_info,
        b"type\0".as_ptr() as *const ::core::ffi::c_char,
        4,
        &raw mut zv,
    );
    {
        // timeZone: debug info array of a temporary IntlTimeZone
        let mut ztz = zval {
            value: zend_value { lval: 0 },
            u1: IS_UNDEF,
            u2: 0,
        };
        timezone_object_construct(cal_zone_id(cal), &raw mut ztz);
        let tz_obj = obj_of_zval(&raw mut ztz);
        let handlers =
            *((tz_obj as *const u8).add(24) as *const *const zend_object_handlers);
        let debug_fn: unsafe extern "C" fn(
            *mut ::core::ffi::c_void,
            *mut i32,
        ) -> *mut zend_array = ::core::mem::transmute((*handlers).rest[16]);
        let mut is_tmp: i32 = 0;
        let debug_info_tz = debug_fn(tz_obj, &raw mut is_tmp);
        let mut ztz_debug = zval {
            value: zend_value { lval: 0 },
            u1: IS_UNDEF,
            u2: 0,
        };
        array_init(&raw mut ztz_debug);
        zend_hash_copy(ztz_debug.value.arr, debug_info_tz, Some(php_zend_helpers::transmute_const(zval_add_ref as *const ())));
        zend_hash_destroy(debug_info_tz);
        _efree(debug_info_tz as *mut ::core::ffi::c_void);
        zend_hash_str_update(
            debug_info,
            b"timeZone\0".as_ptr() as *const ::core::ffi::c_char,
            8,
            &raw mut ztz_debug,
        );
        zval_ptr_dtor(&raw mut ztz);
    }
    {
        let mut uec: UErrorCode = U_ZERO_ERROR;
        let locale = ucal_getLocaleByType(cal, 0, &raw mut uec); // ULOC_VALID_LOCALE
        if php_zend_type_core::value_is_nonpositive(uec) && php_zend_type_core::ptr_is_present(locale.is_null()) {
            retval_stringl(&raw mut zv, locale, libc_strlen(locale));
        } else {
            extern "C" {
                #[link_name = "u_errorName_74"]
                fn u_errorName(code: UErrorCode) -> *const ::core::ffi::c_char;
            }
            let name = u_errorName(uec);
            retval_stringl(&raw mut zv, name, libc_strlen(name));
        }
        zend_hash_str_update(
            debug_info,
            b"locale\0".as_ptr() as *const ::core::ffi::c_char,
            6,
            &raw mut zv,
        );
    }
    {
        let mut zfields = zval {
            value: zend_value { lval: 0 },
            u1: IS_UNDEF,
            u2: 0,
        };
        array_init_size(&raw mut zfields, 24);
        const FIELDS: &[(i32, &[u8])] = &[
            (0, b"era\0"),
            (1, b"year\0"),
            (2, b"month\0"),
            (3, b"week of year\0"),
            (4, b"week of month\0"),
            (6, b"day of year\0"),
            (5, b"day of month\0"),
            (7, b"day of week\0"),
            (8, b"day of week in month\0"),
            (9, b"AM/PM\0"),
            (10, b"hour\0"),
            (11, b"hour of day\0"),
            (12, b"minute\0"),
            (13, b"second\0"),
            (14, b"millisecond\0"),
            (15, b"zone offset\0"),
            (16, b"DST offset\0"),
            (17, b"year for week of year\0"),
            (18, b"localized day of week\0"),
            (19, b"extended year\0"),
            (20, b"julian day\0"),
            (21, b"milliseconds in day\0"),
            (22, b"is leap month\0"),
        ];
        for (field, name) in FIELDS {
            let mut uec: UErrorCode = U_ZERO_ERROR;
            let res = ucal_get(cal, *field, &raw mut uec);
            if php_zend_type_core::value_is_nonpositive(uec) {
                add_assoc_long_ex(
                    &raw mut zfields,
                    name.as_ptr() as *const ::core::ffi::c_char,
                    name.len() - 1,
                    res as i64,
                );
            } else {
                extern "C" {
                    #[link_name = "u_errorName_74"]
                    fn u_errorName(code: UErrorCode) -> *const ::core::ffi::c_char;
                }
                add_assoc_string(
                    &raw mut zfields,
                    name.as_ptr() as *const ::core::ffi::c_char,
                    u_errorName(uec),
                );
            }
        }
        zend_hash_str_update(
            debug_info,
            b"fields\0".as_ptr() as *const ::core::ffi::c_char,
            6,
            &raw mut zfields,
        );
    }
    debug_info
    }
}

/// calendar_register_IntlCalendar_class()
pub fn calendar_register_IntlCalendar_class() {
    unsafe {
    let ce = register_internal_class(
        b"IntlCalendar\0",
        &raw const CLASS_INTLCALENDAR_METHODS as *const zend_function_entry,
        ZEND_ACC_NOT_SERIALIZABLE,
    );
    Calendar_ce_ptr.set(ce);
    for (name, value) in [
        (&b"FIELD_ERA\0"[..], 0i64),
        (b"FIELD_YEAR\0", 1),
        (b"FIELD_MONTH\0", 2),
        (b"FIELD_WEEK_OF_YEAR\0", 3),
        (b"FIELD_WEEK_OF_MONTH\0", 4),
        (b"FIELD_DATE\0", 5),
        (b"FIELD_DAY_OF_YEAR\0", 6),
        (b"FIELD_DAY_OF_WEEK\0", 7),
        (b"FIELD_DAY_OF_WEEK_IN_MONTH\0", 8),
        (b"FIELD_AM_PM\0", 9),
        (b"FIELD_HOUR\0", 10),
        (b"FIELD_HOUR_OF_DAY\0", 11),
        (b"FIELD_MINUTE\0", 12),
        (b"FIELD_SECOND\0", 13),
        (b"FIELD_MILLISECOND\0", 14),
        (b"FIELD_ZONE_OFFSET\0", 15),
        (b"FIELD_DST_OFFSET\0", 16),
        (b"FIELD_YEAR_WOY\0", 17),
        (b"FIELD_DOW_LOCAL\0", 18),
        (b"FIELD_EXTENDED_YEAR\0", 19),
        (b"FIELD_JULIAN_DAY\0", 20),
        (b"FIELD_MILLISECONDS_IN_DAY\0", 21),
        (b"FIELD_IS_LEAP_MONTH\0", 22),
        (b"FIELD_FIELD_COUNT\0", 24),
        (b"FIELD_DAY_OF_MONTH\0", 5),
        (b"DOW_SUNDAY\0", 1),
        (b"DOW_MONDAY\0", 2),
        (b"DOW_TUESDAY\0", 3),
        (b"DOW_WEDNESDAY\0", 4),
        (b"DOW_THURSDAY\0", 5),
        (b"DOW_FRIDAY\0", 6),
        (b"DOW_SATURDAY\0", 7),
        (b"DOW_TYPE_WEEKDAY\0", 0),
        (b"DOW_TYPE_WEEKEND\0", 1),
        (b"DOW_TYPE_WEEKEND_OFFSET\0", 2),
        (b"DOW_TYPE_WEEKEND_CEASE\0", 3),
        (b"WALLTIME_FIRST\0", 1),
        (b"WALLTIME_LAST\0", 0),
        (b"WALLTIME_NEXT_VALID\0", 2),
    ] {
        declare_long_const(ce, name, value);
    }
    (*ce).create_object = Some(calendar_create_object);
    (*ce).default_object_handlers =
        (CALENDAR_HANDLERS.as_ptr() as *const _) as *const ::core::ffi::c_void;
    init_handlers(
        CALENDAR_HANDLERS.as_ptr(),
        INTL_OBJECT_ZO_OFFSET as i32,
        Some(calendar_free_obj),
        None,
        Some(calendar_clone_obj),
    );
    handler_set_debug(&mut *CALENDAR_HANDLERS.as_ptr(), calendar_get_debug_info);

    // IntlGregorianCalendar extends IntlCalendar
    let mut gce: zend_class_entry = ::core::mem::zeroed();
    gce.name = interned(b"IntlGregorianCalendar\0");
    gce.default_object_handlers = &raw const std_object_handlers as *const ::core::ffi::c_void;
    gce.builtin_functions =
        &raw const CLASS_INTLGREGORIANCALENDAR_METHODS as *const zend_function_entry;
    let greg = zend_register_internal_class_with_flags(
        &raw mut gce,
        Calendar_ce_ptr.get(),
        ZEND_ACC_NOT_SERIALIZABLE,
    );
    GregorianCalendar_ce_ptr.set(greg);
    (*greg).create_object = Some(calendar_create_object);
    (*greg).default_object_handlers =
        (CALENDAR_HANDLERS.as_ptr() as *const _) as *const ::core::ffi::c_void;
    }
}

// ---- helpers ----

fn invalid_field(
    execute_data: *mut zend_execute_data,
    field: i64,
    zpp_pos: u32,
) -> bool {
    unsafe {
    if php_zend_type_core::value_is_negative(field) || field >= 24 {
        zend_argument_value_error(
            arg_pos(execute_data, zpp_pos),
            b"must be a valid field\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return true;
    }
    false
    }
}
fn invalid_dow(execute_data: *mut zend_execute_data, dow: i64, zpp_pos: u32) -> bool {
    unsafe {
    if dow < 1 || dow > 7 {
        zend_argument_value_error(
            arg_pos(execute_data, zpp_pos),
            b"must be a valid day of the week\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return true;
    }
    false
    }
}

/// Open calendar for locale + zone ID; type UCAL_DEFAULT (0) or
/// UCAL_GREGORIAN (1).
pub fn open_calendar(
    zone_id: &str,
    locale: *const ::core::ffi::c_char,
    type_: i32,
    status: *mut UErrorCode,
) -> *mut UCalendar {
    unsafe {
    let u = utf8_to_utf16(zone_id.as_bytes()).unwrap_or_default();
    ucal_open(u.as_ptr(), u.len() as i32, locale, type_, status)
    }
}

pub fn zim_IntlCalendar___construct(
    _execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    unsafe {
    zend_throw_exception(
        ::core::ptr::null_mut(),
        b"An object of this type cannot be created with the new operator\0".as_ptr()
            as *const ::core::ffi::c_char,
        0,
    );
    }
}
#[no_mangle]

pub fn zif_intlcal_create_instance(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut timezone_z: *mut zval = ::core::ptr::null_mut();
    let mut locale_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut locale_len: usize = 0;
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"|zs!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut timezone_z,
        &raw mut locale_str,
        &raw mut locale_len,
    ) == FAILURE
    {
        return;
    }
    let Some((timezone_object, timezone_string)) = timezone_arg_zval(timezone_z, 1) else {
        return;
    };
    let Some(zone_id) =
        process_timezone_argument(timezone_object, timezone_string, ::core::ptr::null_mut())
    else {
        retval_null(&mut *(return_value));
        return;
    };
    if php_zend_type_core::ptr_is_absent(locale_str.is_null()) {
        locale_str = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    let cal = open_calendar(&zone_id, locale_str, 0, &raw mut status);
    if php_zend_type_core::ptr_is_absent(cal.is_null()) {
        intl_error_set(
            ::core::ptr::null_mut(),
            status,
            b"Error creating ICU Calendar object\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_null(&mut *(return_value));
        return;
    }
    calendar_object_create(return_value, cal);
    }
}
#[no_mangle]

pub fn zif_intlcal_get_keyword_values_for_locale(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut key_len: usize = 0;
    let mut locale: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut locale_len: usize = 0;
    let mut commonly_used = false;
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"ssb\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut key,
        &raw mut key_len,
        &raw mut locale,
        &raw mut locale_len,
        &raw mut commonly_used,
    ) == FAILURE
    {
        return;
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    let en = ucal_getKeywordValuesForLocale(key, locale, commonly_used as i8, &raw mut status);
    if php_zend_type_core::ptr_is_absent(en.is_null()) {
        intl_error_set(
            ::core::ptr::null_mut(),
            status,
            b"error calling underlying method\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    intl_iterator_from_strings(enum_to_vec(en), return_value);
    }
}
#[no_mangle]

pub fn zif_intlcal_get_now(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    retval_double(&mut *(return_value), ucal_getNow());
    }
}
#[no_mangle]

pub fn zif_intlcal_get_available_locales(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let count = ucal_countAvailable();
    array_init(return_value);
    for i in 0..count {
        let name = ucal_getAvailable(i);
        add_next_index_stringl(return_value, name, libc_strlen(name));
    }
    }
}

/// _php_intlcal_field_uec_ret_in32t_method with limit type, or
/// plain get when limit_type < 0.
fn field_limit_method(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
    limit_type: i32,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut field: i64 = 0;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Ol\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut field,
    ) == FAILURE
    {
        return;
    }
    if invalid_field(execute_data, field, 2) {
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    let result = if php_zend_type_core::value_is_negative(limit_type) {
        ucal_get(cal_handle(co), field as i32, &raw mut (*co).err.code)
    } else {
        ucal_getLimit(
            cal_handle(co),
            field as i32,
            limit_type,
            &raw mut (*co).err.code,
        )
    };
    if check_status(co, b"Call to ICU method has failed\0", return_value) {
        return;
    }
    retval_long(&mut *(return_value), result as i64);
    }
}
#[no_mangle]

pub fn zif_intlcal_get(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    field_limit_method(execute_data, return_value, -1);
    }
}
pub fn zif_intlcal_get_actual_maximum(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    field_limit_method(execute_data, return_value, 5); // UCAL_ACTUAL_MAXIMUM
    }
}
pub fn zif_intlcal_get_actual_minimum(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    field_limit_method(execute_data, return_value, 4); // UCAL_ACTUAL_MINIMUM
    }
}
pub fn zif_intlcal_get_greatest_minimum(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    field_limit_method(execute_data, return_value, 2);
    }
}
pub fn zif_intlcal_get_least_maximum(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    field_limit_method(execute_data, return_value, 3);
    }
}
pub fn zif_intlcal_get_maximum(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    field_limit_method(execute_data, return_value, 1);
    }
}
pub fn zif_intlcal_get_minimum(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    field_limit_method(execute_data, return_value, 0);
    }
}

fn cal_noarg_fetch(
    execute_data: *mut zend_execute_data,
) -> *mut intl_object_layout {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"O\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
    ) == FAILURE
    {
        return ::core::ptr::null_mut();
    }
    cal_fetch_constructed(object)
    }
}
#[no_mangle]

pub fn zif_intlcal_get_time(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let co = cal_noarg_fetch(execute_data);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    let result = ucal_getMillis(cal_handle(co), &raw mut (*co).err.code);
    if check_status(co, b"error calling ICU Calendar::getTime\0", return_value) {
        return;
    }
    retval_double(&mut *(return_value), result);
    }
}
#[no_mangle]

pub fn zif_intlcal_set_time(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut time_arg: f64 = 0.0;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Od\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut time_arg,
    ) == FAILURE
    {
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    if !time_arg.is_finite() {
        intl_errors_set(
            &raw mut (*co).err,
            U_ILLEGAL_ARGUMENT_ERROR,
            b"Timestamp must be finite\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    ucal_setMillis(cal_handle(co), time_arg, &raw mut (*co).err.code);
    if check_status(co, b"Call to underlying method failed\0", return_value) {
        return;
    }
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_intlcal_add(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut field: i64 = 0;
    let mut amount: i64 = 0;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Oll\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut field,
        &raw mut amount,
    ) == FAILURE
    {
        return;
    }
    if invalid_field(execute_data, field, 2) {
        return;
    }
    if value_error_out_of_bound(execute_data, amount, 3) {
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    ucal_add(
        cal_handle(co),
        field as i32,
        amount as i32,
        &raw mut (*co).err.code,
    );
    if check_status(co, b"Call to underlying method failed\0", return_value) {
        return;
    }
    retval_bool(&mut *(return_value), true);
    }
}

fn set_time_zone_impl(
    co: *mut intl_object_layout,
    timezone_object: *mut ::core::ffi::c_void,
    timezone_string: *mut zend_string,
    return_value: *mut zval,
) {
    unsafe {
    if php_zend_type_core::ptr_is_absent(timezone_object.is_null()) && php_zend_type_core::ptr_is_absent(timezone_string.is_null()) {
        retval_bool(&mut *(return_value), true);
        return;
    }
    let Some(zone_id) =
        process_timezone_argument(timezone_object, timezone_string, &raw mut (*co).err)
    else {
        retval_bool(&mut *(return_value), false);
        return;
    };
    let u = utf8_to_utf16(zone_id.as_bytes()).unwrap_or_default();
    let mut status: UErrorCode = U_ZERO_ERROR;
    ucal_setTimeZone(cal_handle(co), u.as_ptr(), u.len() as i32, &raw mut status);
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_intlcal_set_time_zone(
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
        Calendar_ce_ptr.get(),
        &raw mut timezone_z,
    ) == FAILURE
    {
        return;
    }
    let Some((timezone_object, timezone_string)) = timezone_arg_zval(timezone_z, 2) else {
        return;
    };
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    set_time_zone_impl(co, timezone_object, timezone_string, return_value);
    }
}

pub fn zim_IntlCalendar_setTimeZone(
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
    let Some((timezone_object, timezone_string)) = timezone_arg_zval(timezone_z, 1) else {
        return;
    };
    let this = this_ptr(execute_data);
    let co = cal_fetch_constructed(this);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    set_time_zone_impl(co, timezone_object, timezone_string, return_value);
    }
}

fn before_after(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
    after: bool,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut when_object: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"OO\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut when_object,
        Calendar_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    let when_co = cal_fetch_no_reset(when_object);
    if php_zend_type_core::ptr_is_absent((*when_co).handle.is_null()) {
        zend_argument_error(
            ::core::ptr::null_mut(),
            arg_pos(execute_data, 2),
            b"is uninitialized\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut st1: UErrorCode = U_ZERO_ERROR;
    let mut st2: UErrorCode = U_ZERO_ERROR;
    let t1 = ucal_getMillis(cal_handle(co), &raw mut st1);
    let t2 = ucal_getMillis(cal_handle(when_co), &raw mut st2);
    (*co).err.code = if php_zend_type_core::value_is_positive(st1) { st1 } else { st2 };
    if check_status(co, b"Error calling ICU method\0", return_value) {
        return;
    }
    retval_bool(&mut *(return_value), if after { t1 > t2 } else { t1 < t2 });
    }
}
#[no_mangle]

pub fn zif_intlcal_after(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    before_after(execute_data, return_value, true);
    }
}
pub fn zif_intlcal_before(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    before_after(execute_data, return_value, false);
    }
}

/// ICU Calendar::set(y,m,d[,h,min[,sec]]): sets only the
/// given fields; the 5-arg form clears SECOND and
/// MILLISECOND, the 6-arg form clears MILLISECOND (so
/// isSet(SECOND) is false after a 5-arg set until a get()).
fn cal_set_fields(cal: *mut UCalendar, a: &[i32]) {
    unsafe {
    ucal_set(cal, 1, a[0]); // YEAR
    ucal_set(cal, 2, a[1]); // MONTH
    ucal_set(cal, 5, a[2]); // DAY_OF_MONTH
    if a.len() >= 5 {
        ucal_set(cal, 11, a[3]); // HOUR_OF_DAY
        ucal_set(cal, 12, a[4]); // MINUTE
    }
    if a.len() == 5 {
        ucal_clearField(cal, 13); // SECOND
        ucal_clearField(cal, 14); // MILLISECOND
    } else if a.len() >= 6 {
        ucal_set(cal, 13, a[5]); // SECOND
        ucal_clearField(cal, 14);
    }
    }
}
#[no_mangle]

pub fn zif_intlcal_set(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut args = [0i64; 6];
    reset_global_error();
    let this = this_ptr(execute_data);
    let arg_num = num_args(execute_data) as i32 - if php_zend_type_core::ptr_is_absent(this.is_null()) { 1 } else { 0 };
    if php_zend_type_core::ptr_is_present(this.is_null()) && arg_num > 2 {
        zend_error(
            8192, // E_DEPRECATED
            b"Calling IntlCalendar::set() with more than 2 arguments is deprecated, use either IntlCalendar::setDate() or IntlCalendar::setDateTime() instead\0"
                .as_ptr() as *const ::core::ffi::c_char,
        );
        if !eg_exception().is_null() {
            return;
        }
    }
    if zend_parse_method_parameters(
        num_args(execute_data),
        this,
        b"Oll|llll\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut args[0],
        &raw mut args[1],
        &raw mut args[2],
        &raw mut args[3],
        &raw mut args[4],
        &raw mut args[5],
    ) == FAILURE
    {
        return;
    }
    for i in 0..arg_num {
        if value_error_out_of_bound(execute_data, args[i as usize], (i + 2) as u32) {
            return;
        }
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    let cal = cal_handle(co);
    let mut status: UErrorCode = U_ZERO_ERROR;
    match arg_num {
        2 => {
            if invalid_field(execute_data, args[0], 2) {
                return;
            }
            ucal_set(cal, args[0] as i32, args[1] as i32);
        }
        3 => {
            cal_set_fields(cal, &[args[0] as i32, args[1] as i32, args[2] as i32]);
        }
        4 => {
            zend_argument_count_error(
                b"IntlCalendar::set() has no variant with exactly 4 parameters\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            return;
        }
        5 => {
            cal_set_fields(
                cal,
                &[
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                ],
            );
        }
        _ => {
            cal_set_fields(
                cal,
                &[
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                ],
            );
        }
    }
    retval_bool(&mut *(return_value), true);
    }
}

pub fn zim_IntlCalendar_setDate(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let (mut year, mut month, mut day) = (0i64, 0i64, 0i64);
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Olll\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut year,
        &raw mut month,
        &raw mut day,
    ) == FAILURE
    {
        return;
    }
    if value_error_out_of_bound(execute_data, year, 2)
        || value_error_out_of_bound(execute_data, month, 3)
        || value_error_out_of_bound(execute_data, day, 4)
    {
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    cal_set_fields(
        cal_handle(co),
        &[year as i32, month as i32, day as i32],
    );
    }
}

pub fn zim_IntlCalendar_setDateTime(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let (mut year, mut month, mut day, mut hour, mut minute, mut second) =
        (0i64, 0i64, 0i64, 0i64, 0i64, 0i64);
    let mut second_is_null = true;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Olllll|l!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut year,
        &raw mut month,
        &raw mut day,
        &raw mut hour,
        &raw mut minute,
        &raw mut second,
        &raw mut second_is_null,
    ) == FAILURE
    {
        return;
    }
    if value_error_out_of_bound(execute_data, year, 2)
        || value_error_out_of_bound(execute_data, month, 3)
        || value_error_out_of_bound(execute_data, day, 4)
        || value_error_out_of_bound(execute_data, hour, 5)
        || value_error_out_of_bound(execute_data, minute, 6)
    {
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    if second_is_null {
        cal_set_fields(
            cal_handle(co),
            &[
                year as i32,
                month as i32,
                day as i32,
                hour as i32,
                minute as i32,
            ],
        );
    } else {
        if value_error_out_of_bound(execute_data, second, 7) {
            return;
        }
        cal_set_fields(
            cal_handle(co),
            &[
                year as i32,
                month as i32,
                day as i32,
                hour as i32,
                minute as i32,
                second as i32,
            ],
        );
    }
    }
}
#[no_mangle]

pub fn zif_intlcal_roll(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut field: i64 = 0;
    let mut zvalue: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Olz\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut field,
        &raw mut zvalue,
    ) == FAILURE
    {
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    if invalid_field(execute_data, field, 2) {
        return;
    }
    let value: i64;
    let zt = (*zvalue).u1 & 0xff;
    if zt == IS_FALSE || zt == IS_TRUE {
        value = if zt == IS_TRUE { 1 } else { -1 };
        php_error_docref(
            ::core::ptr::null(),
            8192,
            b"Passing bool is deprecated, use 1 or -1 instead\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
    } else {
        value = zval_get_long(zvalue);
        if value_error_out_of_bound(execute_data, value, 3) {
            return;
        }
    }
    ucal_roll(
        cal_handle(co),
        field as i32,
        value as i32,
        &raw mut (*co).err.code,
    );
    if check_status(co, b"Error calling ICU Calendar::roll\0", return_value) {
        return;
    }
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_intlcal_clear(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut field: i64 = 0;
    let mut field_is_null = true;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"O|l!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut field,
        &raw mut field_is_null,
    ) == FAILURE
    {
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    if field_is_null {
        ucal_clear(cal_handle(co));
    } else {
        if invalid_field(execute_data, field, 2) {
            return;
        }
        ucal_clearField(cal_handle(co), field as i32);
    }
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_intlcal_field_difference(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut when: f64 = 0.0;
    let mut field: i64 = 0;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Odl\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut when,
        &raw mut field,
    ) == FAILURE
    {
        return;
    }
    if invalid_field(execute_data, field, 3) {
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    let result = ucal_getFieldDifference(
        cal_handle(co),
        when,
        field as i32,
        &raw mut (*co).err.code,
    );
    if check_status(co, b"Call to ICU method has failed\0", return_value) {
        return;
    }
    retval_long(&mut *(return_value), result as i64);
    }
}
#[no_mangle]

pub fn zif_intlcal_get_day_of_week_type(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut dow: i64 = 0;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Ol\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut dow,
    ) == FAILURE
    {
        return;
    }
    if invalid_dow(execute_data, dow, 2) {
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    let result = ucal_getDayOfWeekType(cal_handle(co), dow as i32, &raw mut (*co).err.code);
    if check_status(co, b"Call to ICU method has failed\0", return_value) {
        return;
    }
    retval_long(&mut *(return_value), result as i64);
    }
}
#[no_mangle]

pub fn zif_intlcal_get_first_day_of_week(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let co = cal_noarg_fetch(execute_data);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    let result = ucal_getAttribute(cal_handle(co), 1); // UCAL_FIRST_DAY_OF_WEEK
    if check_status(co, b"Call to ICU method has failed\0", return_value) {
        return;
    }
    retval_long(&mut *(return_value), result as i64);
    }
}
#[no_mangle]

pub fn zif_intlcal_get_locale(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut locale_type: i64 = 0;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Ol\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut locale_type,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::value_is_not_one(locale_type) && php_zend_type_core::value_is_nonzero(locale_type) {
        // ULOC_ACTUAL_LOCALE=1, ULOC_VALID_LOCALE=0
        zend_argument_value_error(
            arg_pos(execute_data, 2),
            b"must be either Locale::ACTUAL_LOCALE or Locale::VALID_LOCALE\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    let locale = ucal_getLocaleByType(
        cal_handle(co),
        locale_type as i32,
        &raw mut (*co).err.code,
    );
    if check_status(co, b"Call to ICU method has failed\0", return_value) {
        return;
    }
    retval_stringl(return_value, locale, libc_strlen(locale));
    }
}
#[no_mangle]

pub fn zif_intlcal_get_minimal_days_in_first_week(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let co = cal_noarg_fetch(execute_data);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    let result = ucal_getAttribute(cal_handle(co), 2);
    if check_status(co, b"Call to ICU method has failed\0", return_value) {
        return;
    }
    retval_long(&mut *(return_value), result as i64);
    }
}
#[no_mangle]

pub fn zif_intlcal_get_time_zone(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let co = cal_noarg_fetch(execute_data);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    timezone_object_construct(cal_zone_id(cal_handle(co)), return_value);
    }
}
#[no_mangle]

pub fn zif_intlcal_get_type(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let co = cal_noarg_fetch(execute_data);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    let type_ = cal_type(cal_handle(co));
    retval_stringl(
        return_value,
        type_.as_ptr() as *const ::core::ffi::c_char,
        type_.len(),
    );
    }
}
#[no_mangle]

pub fn zif_intlcal_get_weekend_transition(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut dow: i64 = 0;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Ol\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut dow,
    ) == FAILURE
    {
        return;
    }
    if invalid_dow(execute_data, dow, 2) {
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    let res = ucal_getWeekendTransition(cal_handle(co), dow as i32, &raw mut (*co).err.code);
    if check_status(co, b"Error calling ICU method\0", return_value) {
        return;
    }
    retval_long(&mut *(return_value), res as i64);
    }
}
#[no_mangle]

pub fn zif_intlcal_in_daylight_time(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let co = cal_noarg_fetch(execute_data);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    let ret = ucal_inDaylightTime(cal_handle(co), &raw mut (*co).err.code);
    if check_status(co, b"Error calling ICU method\0", return_value) {
        return;
    }
    retval_bool(&mut *(return_value), php_zend_type_core::value_is_nonzero(ret));
    }
}
#[no_mangle]

pub fn zif_intlcal_is_equivalent_to(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut other_object: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"OO\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut other_object,
        Calendar_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let other_co = cal_fetch_no_reset(other_object);
    if php_zend_type_core::ptr_is_absent((*other_co).handle.is_null()) {
        zend_argument_error(
            ::core::ptr::null_mut(),
            arg_pos(execute_data, 2),
            b"is uninitialized\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    retval_bool(&mut *(return_value), ucal_equivalentTo(cal_handle(co), cal_handle(other_co)) != 0);
    }
}
#[no_mangle]

pub fn zif_intlcal_is_lenient(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let co = cal_noarg_fetch(execute_data);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    retval_bool(&mut *(return_value), ucal_getAttribute(cal_handle(co), 0) != 0);
    }
}
#[no_mangle]

pub fn zif_intlcal_is_set(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut field: i64 = 0;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Ol\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut field,
    ) == FAILURE
    {
        return;
    }
    if invalid_field(execute_data, field, 2) {
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    retval_bool(&mut *(return_value), ucal_isSet(cal_handle(co), field as i32) != 0);
    }
}
#[no_mangle]

pub fn zif_intlcal_is_weekend(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut date: f64 = 0.0;
    let mut date_is_null = true;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"O|d!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut date,
        &raw mut date_is_null,
    ) == FAILURE
    {
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    if date_is_null {
        let mut status: UErrorCode = U_ZERO_ERROR;
        let millis = ucal_getMillis(cal_handle(co), &raw mut status);
        let ret = ucal_isWeekend(cal_handle(co), millis, &raw mut (*co).err.code);
        if check_status(co, b"Error calling ICU method\0", return_value) {
            return;
        }
        retval_bool(&mut *(return_value), php_zend_type_core::value_is_nonzero(ret));
    } else {
        let ret = ucal_isWeekend(cal_handle(co), date, &raw mut (*co).err.code);
        if check_status(co, b"Error calling ICU method\0", return_value) {
            return;
        }
        retval_bool(&mut *(return_value), php_zend_type_core::value_is_nonzero(ret));
    }
    }
}
#[no_mangle]

pub fn zif_intlcal_set_first_day_of_week(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut dow: i64 = 0;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Ol\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut dow,
    ) == FAILURE
    {
        return;
    }
    if invalid_dow(execute_data, dow, 2) {
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    ucal_setAttribute(cal_handle(co), 1, dow as i32);
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_intlcal_set_lenient(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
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
        Calendar_ce_ptr.get(),
        &raw mut is_lenient,
    ) == FAILURE
    {
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    ucal_setAttribute(cal_handle(co), 0, is_lenient as i32);
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_intlcal_set_minimal_days_in_first_week(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut num_days: i64 = 0;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Ol\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut num_days,
    ) == FAILURE
    {
        return;
    }
    if !crate::intl_core::minimal_days_valid(num_days) {
        zend_argument_value_error(
            arg_pos(execute_data, 2),
            b"must be between 1 and 7\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    ucal_setAttribute(cal_handle(co), 2, num_days as i32);
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_intlcal_equals(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut other_object: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"OO\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut other_object,
        Calendar_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    let other_co = cal_fetch_no_reset(other_object);
    if php_zend_type_core::ptr_is_absent((*other_co).handle.is_null()) {
        zend_argument_error(
            ::core::ptr::null_mut(),
            arg_pos(execute_data, 2),
            b"is uninitialized\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    // Calendar::equals measured: same instant only (type,
    // zone, locale, lenient, first-day do not affect it).
    let t1 = ucal_getMillis(cal_handle(co), &raw mut (*co).err.code);
    if check_status(co, b"error calling ICU Calendar::equals\0", return_value) {
        return;
    }
    let mut st2: UErrorCode = U_ZERO_ERROR;
    let t2 = ucal_getMillis(cal_handle(other_co), &raw mut st2);
    retval_bool(&mut *(return_value), t1 == t2);
    }
}
#[no_mangle]

pub fn zif_intlcal_get_repeated_wall_time_option(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let co = cal_noarg_fetch(execute_data);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    retval_long(&mut *(return_value), ucal_getAttribute(cal_handle(co), 3) as i64);
    }
}
pub fn zif_intlcal_get_skipped_wall_time_option(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let co = cal_noarg_fetch(execute_data);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    retval_long(&mut *(return_value), ucal_getAttribute(cal_handle(co), 4) as i64);
    }
}
pub fn zif_intlcal_set_repeated_wall_time_option(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut option: i64 = 0;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Ol\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut option,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::value_is_not_one(option) && php_zend_type_core::value_is_nonzero(option) {
        zend_argument_value_error(
            arg_pos(execute_data, 2),
            b"must be either IntlCalendar::WALLTIME_FIRST or IntlCalendar::WALLTIME_LAST\0"
                .as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    ucal_setAttribute(cal_handle(co), 3, option as i32);
    retval_bool(&mut *(return_value), true);
    }
}
pub fn zif_intlcal_set_skipped_wall_time_option(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut option: i64 = 0;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Ol\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Calendar_ce_ptr.get(),
        &raw mut option,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::value_is_not_one(option) && php_zend_type_core::value_is_nonzero(option) && option != 2 {
        zend_argument_value_error(
            arg_pos(execute_data, 2),
            b"must be one of IntlCalendar::WALLTIME_FIRST, IntlCalendar::WALLTIME_LAST, or IntlCalendar::WALLTIME_NEXT_VALID\0"
                .as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    ucal_setAttribute(cal_handle(co), 4, option as i32);
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_intlcal_from_date_time(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut date_obj: *mut ::core::ffi::c_void = ::core::ptr::null_mut();
    let mut date_str: *mut zend_string = ::core::ptr::null_mut();
    let mut locale_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut locale_len: usize = 0;
    reset_global_error();
    let mut date_z: *mut zval = ::core::ptr::null_mut();
    if zend_parse_parameters(
        num_args(execute_data),
        b"z|s!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut date_z,
        &raw mut locale_str,
        &raw mut locale_len,
    ) == FAILURE
    {
        return;
    }
    {
        let dz = zval_deref(date_z);
        match (*dz).u1 & 0xff {
            IS_STRING => date_str = (*dz).value.str_0,
            IS_OBJECT => {
                if instanceof_ce(ce_of_object(obj_of_zval(dz)), php_date_get_interface_ce()) {
                    date_obj = obj_of_zval(dz);
                } else {
                    zend_argument_type_error(
                        1,
                        b"must be of type DateTime|string, %s given\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        zend_zval_value_name(dz),
                    );
                    return;
                }
            }
            _ => {
                zend_argument_type_error(
                    1,
                    b"must be of type DateTime|string, %s given\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    zend_zval_value_name(dz),
                );
                return;
            }
        }
    }
    let mut zv_tmp = zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    };
    if php_zend_type_core::ptr_is_present(date_str.is_null()) {
        object_init_ex(&raw mut zv_tmp, php_date_get_date_ce());
        let mut zv_arg = zval {
            value: zend_value { lval: 0 },
            u1: IS_UNDEF,
            u2: 0,
        };
        retval_str(&raw mut zv_arg, zstr_copy(date_str));
        let ce = ce_of_object(obj_of_zval(&raw mut zv_tmp));
        let ctor = *((ce as *const u8).add(256) as *const *mut ::core::ffi::c_void);
        zend_call_known_instance_method_with_1_params(
            ctor,
            obj_of_zval(&raw mut zv_tmp),
            ::core::ptr::null_mut(),
            &raw mut zv_arg,
        );
        zval_ptr_dtor(&raw mut zv_arg);
        date_obj = obj_of_zval(&raw mut zv_tmp);
        if !eg_exception().is_null() {
            zend_object_store_ctor_failed(date_obj);
            zval_ptr_dtor(&raw mut zv_tmp);
            return;
        }
    }
    let time_ptr = *((date_obj as *const u8).sub(8) as *const *mut u8);
    if php_zend_type_core::ptr_is_absent(time_ptr.is_null()) {
        intl_error_set(
            ::core::ptr::null_mut(),
            U_ILLEGAL_ARGUMENT_ERROR,
            b"DateTime object is unconstructed\0".as_ptr() as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(date_str.is_null()) {
            zval_ptr_dtor(&raw mut zv_tmp);
        }
        return;
    }
    let mut zv_timestamp = zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    };
    zend_call_method_with_0_params(
        date_obj,
        ce_of_object(date_obj),
        ::core::ptr::null_mut(),
        b"gettimestamp\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut zv_timestamp,
    );
    if zv_timestamp.u1 & 0xff != IS_LONG {
        intl_error_set(
            ::core::ptr::null_mut(),
            U_ILLEGAL_ARGUMENT_ERROR,
            b"bad DateTime; call to DateTime::getTimestamp() failed\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(&raw mut zv_timestamp);
        if php_zend_type_core::ptr_is_present(date_str.is_null()) {
            zval_ptr_dtor(&raw mut zv_tmp);
        }
        return;
    }
    let is_localtime = *(time_ptr.add(228) as *const u32);
    let zone_id = if php_zend_type_core::value_is_zero(is_localtime) {
        Some("GMT".to_string())
    } else {
        let zone_type = *(time_ptr.add(232) as *const u32) as i32;
        convert_datetimezone_id(
            zone_type,
            (date_obj as *mut u8).sub(8),
            true,
            ::core::ptr::null_mut(),
        )
    };
    let Some(zone_id) = zone_id else {
        if php_zend_type_core::ptr_is_present(date_str.is_null()) {
            zval_ptr_dtor(&raw mut zv_tmp);
        }
        return;
    };
    if php_zend_type_core::ptr_is_absent(locale_str.is_null()) {
        locale_str = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    let cal = open_calendar(&zone_id, locale_str, 0, &raw mut status);
    if php_zend_type_core::ptr_is_absent(cal.is_null()) {
        intl_error_set(
            ::core::ptr::null_mut(),
            status,
            b"error creating ICU Calendar object\0".as_ptr() as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(date_str.is_null()) {
            zval_ptr_dtor(&raw mut zv_tmp);
        }
        return;
    }
    ucal_setMillis(cal, zv_timestamp.value.lval as f64 * 1000.0, &raw mut status);
    if php_zend_type_core::value_is_positive(status) {
        ucal_close(cal);
        intl_error_set(
            ::core::ptr::null_mut(),
            status,
            b"error creating ICU Calendar::setTime()\0".as_ptr() as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(date_str.is_null()) {
            zval_ptr_dtor(&raw mut zv_tmp);
        }
        return;
    }
    calendar_object_create(return_value, cal);
    if php_zend_type_core::ptr_is_present(date_str.is_null()) {
        zval_ptr_dtor(&raw mut zv_tmp);
    }
    }
}
#[no_mangle]

pub fn zif_intlcal_to_date_time(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let co = cal_noarg_fetch(execute_data);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    let date = ucal_getMillis(cal_handle(co), &raw mut (*co).err.code) / 1000.0;
    if check_status(co, b"Call to ICU method has failed\0", return_value) {
        return;
    }
    if date > i64::MAX as f64 || date < i64::MIN as f64 {
        intl_errors_set(
            &raw mut (*co).err,
            U_ILLEGAL_ARGUMENT_ERROR,
            b"The calendar date is out of the range for a 64-bit integer\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    let ts = date as i64;
    let ts_str = format!("@{}", ts);
    let mut ts_zval = zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    };
    retval_stringl(
        &raw mut ts_zval,
        ts_str.as_ptr() as *const ::core::ffi::c_char,
        ts_str.len(),
    );
    let mut timezone_zval = zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    };
    if !crate::ext_intl_stage5_common::convert_to_datetimezone(
        &cal_zone_id(cal_handle(co)),
        &raw mut (*co).err,
        &raw mut timezone_zval,
    ) {
        zval_ptr_dtor(&raw mut ts_zval);
        retval_bool(&mut *(return_value), false);
        return;
    }
    object_init_ex(return_value, php_date_get_date_ce());
    let ce = ce_of_object(obj_of_zval(return_value));
    let ctor = *((ce as *const u8).add(256) as *const *mut ::core::ffi::c_void);
    zend_call_known_instance_method_with_2_params(
        ctor,
        obj_of_zval(return_value),
        ::core::ptr::null_mut(),
        &raw mut ts_zval,
        &raw mut timezone_zval,
    );
    if !eg_exception().is_null() {
        zend_object_store_ctor_failed(obj_of_zval(return_value));
        zval_ptr_dtor(return_value);
        zval_ptr_dtor(&raw mut ts_zval);
        zval_ptr_dtor(&raw mut timezone_zval);
        retval_bool(&mut *(return_value), false);
        return;
    }
    zval_ptr_dtor(&raw mut ts_zval);
    let mut retval = zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    };
    zend_call_method_with_1_params(
        obj_of_zval(return_value),
        ::core::ptr::null_mut(),
        ::core::ptr::null_mut(),
        b"settimezone\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut retval,
        &raw mut timezone_zval,
    );
    if retval.u1 & 0xff == IS_UNDEF || retval.u1 & 0xff == IS_FALSE {
        intl_errors_set(
            &raw mut (*co).err,
            U_ILLEGAL_ARGUMENT_ERROR,
            b"call to DateTime::setTimeZone has failed\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(return_value);
        retval_bool(&mut *(return_value), false);
    }
    zval_ptr_dtor(&raw mut timezone_zval);
    if retval.u1 & 0xff != IS_UNDEF {
        zval_ptr_dtor(&raw mut retval);
    }
    }
}
#[no_mangle]

pub fn zif_intlcal_get_error_code(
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
        Calendar_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let co = cal_fetch_no_reset(object);
    retval_long(&mut *(return_value), (*co).err.code as i64);
    }
}
pub fn zif_intlcal_get_error_message(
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
        Calendar_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let co = cal_fetch_no_reset(object);
    let message = intl_error_get_message(&raw mut (*co).err);
    retval_str(return_value, message);
    }
}

// ---- IntlGregorianCalendar ----

fn greg_fetch(
    execute_data: *mut zend_execute_data,
    spec: &[u8],
    object: *mut *mut zval,
    a1: *mut i64,
) -> *mut intl_object_layout {
    unsafe {
    reset_global_error();
    let rc = if php_zend_type_core::ptr_is_absent(a1.is_null()) {
        zend_parse_method_parameters(
            num_args(execute_data),
            this_ptr(execute_data),
            spec.as_ptr() as *const ::core::ffi::c_char,
            object,
            GregorianCalendar_ce_ptr.get(),
        )
    } else {
        zend_parse_method_parameters(
            num_args(execute_data),
            this_ptr(execute_data),
            spec.as_ptr() as *const ::core::ffi::c_char,
            object,
            GregorianCalendar_ce_ptr.get(),
            a1,
        )
    };
    if rc == FAILURE {
        return ::core::ptr::null_mut();
    }
    cal_fetch_constructed(*object)
    }
}
#[no_mangle]

pub fn zif_intlgregcal_set_gregorian_change(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut date: f64 = 0.0;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Od\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        GregorianCalendar_ce_ptr.get(),
        &raw mut date,
    ) == FAILURE
    {
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    ucal_setGregorianChange(cal_handle(co), date, &raw mut (*co).err.code);
    if check_status(co, b"error calling ICU method\0", return_value) {
        return;
    }
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_intlgregcal_get_gregorian_change(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let co = greg_fetch(execute_data, b"O\0", &raw mut object, ::core::ptr::null_mut());
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    retval_double(&mut *(return_value), ucal_getGregorianChange(cal_handle(co), &raw mut status));
    }
}
#[no_mangle]

pub fn zif_intlgregcal_is_leap_year(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut year: i64 = 0;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Ol\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        GregorianCalendar_ce_ptr.get(),
        &raw mut year,
    ) == FAILURE
    {
        return;
    }
    if !crate::intl_core::int32_arg_valid(year) {
        zend_argument_value_error(
            arg_pos(execute_data, 2),
            b"must be between %d and %d\0".as_ptr() as *const ::core::ffi::c_char,
            i32::MIN,
            i32::MAX,
        );
        return;
    }
    let co = cal_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    // GregorianCalendar::isLeapYear: proleptic Gregorian rule.
    let y = year;
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    retval_bool(&mut *(return_value), leap);
    }
}

/// set_gregorian_calendar_time_zone: PHP default zone.
fn greg_set_default_zone(cal: *mut UCalendar) {
    unsafe {
    let tzinfo = get_timezone_info() as *const u8;
    let name = *(tzinfo as *const *const ::core::ffi::c_char);
    let id_str = String::from_utf8_lossy(::core::slice::from_raw_parts(
        name as *const u8,
        libc_strlen(name),
    ))
    .into_owned();
    let created = tz_create_id(&id_str);
    let u = utf8_to_utf16(created.as_bytes()).unwrap_or_default();
    let mut status: UErrorCode = U_ZERO_ERROR;
    ucal_setTimeZone(cal, u.as_ptr(), u.len() as i32, &raw mut status);
    }
}

fn greg_create_from_fields(
    largs: &[i64],
    variant: usize,
    return_value: *mut zval,
) -> bool {
    unsafe {
    // GregorianCalendar(year, month, day[, hour, minute[, second]])
    // in ICU default zone, then adopt PHP default zone.
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut zone_buf = [0u16; 128];
    let n = ucal_getDefaultTimeZone(zone_buf.as_mut_ptr(), 128, &raw mut status);
    let zone_id = utf16_to_string(&zone_buf[..n.max(0) as usize]);
    let cal = open_calendar(
        &zone_id,
        b"en_US\0".as_ptr() as *const ::core::ffi::c_char,
        1, // UCAL_GREGORIAN
        &raw mut status,
    );
    if php_zend_type_core::ptr_is_absent(cal.is_null()) {
        intl_error_set(
            ::core::ptr::null_mut(),
            status,
            b"Error creating ICU GregorianCalendar from date\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return false;
    }
    ucal_clear(cal);
    match variant {
        3 => cal_set_fields(cal, &[largs[0] as i32, largs[1] as i32, largs[2] as i32]),
        5 => cal_set_fields(
            cal,
            &[
                largs[0] as i32,
                largs[1] as i32,
                largs[2] as i32,
                largs[3] as i32,
                largs[4] as i32,
            ],
        ),
        _ => cal_set_fields(
            cal,
            &[
                largs[0] as i32,
                largs[1] as i32,
                largs[2] as i32,
                largs[3] as i32,
                largs[4] as i32,
                largs[5] as i32,
            ],
        ),
    }
    greg_set_default_zone(cal);
    object_init_ex(return_value, GregorianCalendar_ce_ptr.get());
    let co = cal_fetch_no_reset(return_value);
    (*co).handle = cal as *mut ::core::ffi::c_void;
    true
    }
}

fn greg_constructor_body(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
    is_constructor: bool,
) {
    unsafe {
    let mut timezone_object: *mut ::core::ffi::c_void = ::core::ptr::null_mut();
    let mut timezone_string: *mut zend_string = ::core::ptr::null_mut();
    let mut locale: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut locale_len: usize = 0;
    let mut largs = [0i64; 6];
    reset_global_error();
    if is_constructor && num_args(execute_data) > 2 {
        zend_error(
            8192,
            b"Calling IntlGregorianCalendar::__construct() with more than 2 arguments is deprecated, use either IntlGregorianCalendar::createFromDate() or IntlGregorianCalendar::createFromDateTime() instead\0"
                .as_ptr() as *const ::core::ffi::c_char,
        );
        if !eg_exception().is_null() {
            return;
        }
    }
    let nargs = num_args(execute_data) as usize;
    let mut args = [zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    }; 6];
    if nargs > 6 || zend_get_parameters_array_ex(nargs as u32, args.as_mut_ptr()) == FAILURE {
        zend_argument_count_error(b"Too many arguments\0".as_ptr() as *const ::core::ffi::c_char);
        return;
    }
    let mut variant = nargs;
    while php_zend_type_core::value_is_positive(variant) && args[variant - 1].u1 & 0xff == IS_NULL {
        variant -= 1;
    }
    if variant == 4 {
        zend_argument_count_error(
            b"No variant with 4 arguments (excluding trailing NULLs)\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if variant <= 2 {
        let (mut d1, mut d2, mut d3, mut d4): (
            *mut zval,
            *mut zval,
            *mut zval,
            *mut zval,
        ) = (
            ::core::ptr::null_mut(),
            ::core::ptr::null_mut(),
            ::core::ptr::null_mut(),
            ::core::ptr::null_mut(),
        );
        let mut timezone_z: *mut zval = ::core::ptr::null_mut();
        if zend_parse_parameters(
            nargs as u32,
            b"|zs!zzzz\0".as_ptr() as *const ::core::ffi::c_char,
            &raw mut timezone_z,
            &raw mut locale,
            &raw mut locale_len,
            &raw mut d1,
            &raw mut d2,
            &raw mut d3,
            &raw mut d4,
        ) == FAILURE
        {
            return;
        }
        let Some((tz_obj, tz_str)) = timezone_arg_zval(timezone_z, 1) else {
            return;
        };
        timezone_object = tz_obj;
        timezone_string = tz_str;
    }
    if variant > 2
        && zend_parse_parameters(
            nargs as u32,
            b"lll|lll\0".as_ptr() as *const ::core::ffi::c_char,
            &raw mut largs[0],
            &raw mut largs[1],
            &raw mut largs[2],
            &raw mut largs[3],
            &raw mut largs[4],
            &raw mut largs[5],
        ) == FAILURE
    {
        return;
    }
    let co = cal_fetch_no_reset(return_value);
    if php_zend_type_core::ptr_is_present((*co).handle.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"IntlGregorianCalendar object is already constructed\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if variant <= 2 {
        let Some(zone_id) =
            process_timezone_argument(timezone_object, timezone_string, ::core::ptr::null_mut())
        else {
            if eg_exception().is_null() {
                zend_throw_exception(
                    IntlException_ce_ptr.get() as *mut _,
                    b"Constructor failed\0".as_ptr() as *const ::core::ffi::c_char,
                    0,
                );
            }
            if !is_constructor {
                zval_ptr_dtor(return_value);
                retval_null(&mut *(return_value));
            }
            return;
        };
        if php_zend_type_core::ptr_is_absent(locale.is_null()) {
            locale = intl_locale_get_default() as *mut ::core::ffi::c_char;
        }
        let mut status: UErrorCode = U_ZERO_ERROR;
        let cal = open_calendar(&zone_id, locale, 1, &raw mut status);
        if php_zend_type_core::ptr_is_absent(cal.is_null()) || php_zend_type_core::value_is_positive(status) {
            if php_zend_type_core::ptr_is_present(cal.is_null()) {
                ucal_close(cal);
            }
            intl_error_set(
                ::core::ptr::null_mut(),
                status,
                b"error creating ICU GregorianCalendar from time zone and locale\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            if !is_constructor {
                zval_ptr_dtor(return_value);
                retval_null(&mut *(return_value));
            }
            return;
        }
        (*co).handle = cal as *mut ::core::ffi::c_void;
    } else {
        for i in 0..variant {
            if !crate::intl_core::int32_arg_valid(largs[i]) {
                zend_argument_value_error(
                    (i + 1) as u32,
                    b"must be between %d and %d\0".as_ptr() as *const ::core::ffi::c_char,
                    i32::MIN,
                    i32::MAX,
                );
                return;
            }
        }
        // Build into a temp then move handle into return_value.
        let mut tmp = zval {
            value: zend_value { lval: 0 },
            u1: IS_UNDEF,
            u2: 0,
        };
        if !greg_create_from_fields(&largs, variant, &raw mut tmp) {
            if !is_constructor {
                zval_ptr_dtor(return_value);
                retval_null(&mut *(return_value));
            }
            return;
        }
        let tmp_co = cal_fetch_no_reset(&raw mut tmp);
        (*co).handle = (*tmp_co).handle;
        (*tmp_co).handle = ::core::ptr::null_mut();
        zval_ptr_dtor(&raw mut tmp);
    }
    }
}
#[no_mangle]

pub fn zif_intlgregcal_create_instance(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    object_init_ex(return_value, GregorianCalendar_ce_ptr.get());
    greg_constructor_body(execute_data, return_value, false);
    }
}

pub fn zim_IntlGregorianCalendar___construct(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    // INTL_G(use_exceptions)=true, error_level=0 during ctor.
    let globals = crate::ext_intl_stage3_common::intl_globals.as_ptr() as *mut u8;
    let old_use_exceptions = *(globals.add(56) as *const bool);
    let old_error_level = *(globals.add(48) as *const i64);
    *(globals.add(56) as *mut bool) = true;
    *(globals.add(48) as *mut i64) = 0;
    let this = this_ptr(execute_data);
    greg_constructor_body(execute_data, this, true);
    *(globals.add(56) as *mut bool) = old_use_exceptions;
    *(globals.add(48) as *mut i64) = old_error_level;
    let _ = return_value;
    }
}

pub fn zim_IntlGregorianCalendar_createFromDate(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let (mut year, mut month, mut day) = (0i64, 0i64, 0i64);
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"lll\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut year,
        &raw mut month,
        &raw mut day,
    ) == FAILURE
    {
        return;
    }
    for (v, pos) in [(year, 1u32), (month, 2), (day, 3)] {
        if !crate::intl_core::int32_arg_valid(v) {
            zend_argument_value_error(
                pos,
                b"must be between %d and %d\0".as_ptr() as *const ::core::ffi::c_char,
                i32::MIN,
                i32::MAX,
            );
            return;
        }
    }
    greg_create_from_fields(&[year, month, day, 0, 0, 0], 3, return_value);
    }
}

pub fn zim_IntlGregorianCalendar_createFromDateTime(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let (mut year, mut month, mut day, mut hour, mut minute, mut second) =
        (0i64, 0i64, 0i64, 0i64, 0i64, 0i64);
    let mut second_is_null = true;
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"lllll|l!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut year,
        &raw mut month,
        &raw mut day,
        &raw mut hour,
        &raw mut minute,
        &raw mut second,
        &raw mut second_is_null,
    ) == FAILURE
    {
        return;
    }
    for (v, pos) in [(year, 1u32), (month, 2), (day, 3), (hour, 4), (minute, 5)] {
        if !crate::intl_core::int32_arg_valid(v) {
            zend_argument_value_error(
                pos,
                b"must be between %d and %d\0".as_ptr() as *const ::core::ffi::c_char,
                i32::MIN,
                i32::MAX,
            );
            return;
        }
    }
    if second_is_null {
        greg_create_from_fields(&[year, month, day, hour, minute, 0], 5, return_value);
    } else {
        if !crate::intl_core::int32_arg_valid(second) {
            zend_argument_value_error(
                6,
                b"must be between %d and %d\0".as_ptr() as *const ::core::ffi::c_char,
                i32::MIN,
                i32::MAX,
            );
            return;
        }
        greg_create_from_fields(
            &[year, month, day, hour, minute, second],
            6,
            return_value,
        );
    }
    }
}
