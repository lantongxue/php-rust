// Round 522 stage 5: IntlTimeZone + IntlIterator hand
// translations (upstream timezone/timezone_class.cpp,
// timezone/timezone_methods.cpp, common/common_enum.cpp are
// C++ binding ICU TimeZone/StringEnumeration; translated to
// Rust binding the ICU 74 C API ucal_*/uenum_*/udat_*).
// Calendar and DateFormatter handlers live in
// ext_intl_stage5_calendar.rs / ext_intl_stage5_dateformatter.rs
// and are re-exported here for the arginfo method tables.

use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;
use crate::ext_intl_stage4_common::*;
use crate::ext_intl_stage5_arginfo::*;
use crate::ext_intl_stage5_common::*;

pub use crate::ext_intl_stage5_calendar::*;
pub use crate::ext_intl_stage5_dateformatter::*;

unsafe extern "C" {
    fn zend_class_implements(
        class_entry: *mut zend_class_entry,
        num_interfaces: ::core::ffi::c_int,
        ...
    );
}

pub static TimeZone_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());
pub static IntlIterator_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());

pub fn timezone_ce() -> *mut zend_class_entry {
    TimeZone_ce_ptr.get()
    }

static TIMEZONE_HANDLERS: php_zend_helpers::SyncCell<zend_object_handlers> = php_zend_helpers::SyncCell::new(zend_object_handlers {
    offset: 0,
    _pad: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    rest: [::core::ptr::null_mut(); 22],
});
static INTLITERATOR_HANDLERS: php_zend_helpers::SyncCell<zend_object_handlers> = php_zend_helpers::SyncCell::new(zend_object_handlers {
    offset: 0,
    _pad: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    rest: [::core::ptr::null_mut(); 22],
});

// ---- IntlTimeZone object plumbing ----

fn tz_fetch(object: *mut zval) -> *mut timezone_object_layout {
    unsafe {
    let to = (obj_of_zval(object) as *mut u8).sub(TIMEZONE_ZO_OFFSET)
        as *mut timezone_object_layout;
    intl_error_reset(&raw mut (*to).err as *mut intl_error);
    to
    }
}
fn tz_fetch_no_reset(object: *mut zval) -> *mut timezone_object_layout {
    (obj_of_zval(object) as *mut u8).wrapping_sub(TIMEZONE_ZO_OFFSET) as *mut timezone_object_layout
    }
fn tz_id(mut to: *mut timezone_object_layout) -> String {
    unsafe {
    (&*((*to).handle as *const String)).clone()
    }
}

/// TIMEZONE_METHOD_FETCH_OBJECT: null when Error thrown.
fn tz_fetch_constructed(object: *mut zval) -> *mut timezone_object_layout {
    unsafe {
    let to = tz_fetch(object);
    if php_zend_type_core::ptr_is_absent((*to).handle.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Found unconstructed IntlTimeZone\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut();
    }
    to
    }
}

/// timezone_object_construct(zone, object, owned)
pub fn timezone_object_construct(id: String, object: *mut zval) {
    unsafe {
    object_init_ex(object, TimeZone_ce_ptr.get());
    let to = tz_fetch_no_reset(object);
    (*to).handle = Box::into_raw(Box::new(id)) as *mut ::core::ffi::c_void;
    (*to).should_delete = true;
    }
}

fn timezone_free_obj(object: *mut ::core::ffi::c_void) {
    unsafe {
    let to = (object as *mut u8).sub(TIMEZONE_ZO_OFFSET) as *mut timezone_object_layout;
    if php_zend_type_core::ptr_is_present((*to).handle.is_null()) && (*to).should_delete {
        drop(Box::from_raw((*to).handle as *mut String));
        (*to).handle = ::core::ptr::null_mut();
    }
    intl_error_reset(&raw mut (*to).err as *mut intl_error);
    zend_object_std_dtor(object);
    }
}

fn timezone_create_object(
    ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let obj = alloc_object(TIMEZONE_OBJECT_SIZE, TIMEZONE_ZO_OFFSET, ce);
    let to = obj as *mut timezone_object_layout;
    intl_error_init(&raw mut (*to).err);
    (*to).handle = ::core::ptr::null_mut();
    (*to).should_delete = false;
    let zo = obj.add(TIMEZONE_ZO_OFFSET);
    set_handlers(zo, (TIMEZONE_HANDLERS.as_ptr() as *const _));
    zo as *mut ::core::ffi::c_void
    }
}

fn timezone_clone_obj(
    object: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let to_orig = (object as *mut u8).sub(TIMEZONE_ZO_OFFSET) as *mut timezone_object_layout;
    let ce = ce_of_object(object);
    let ret_val = timezone_create_object(ce);
    let to_new = (ret_val as *mut u8).sub(TIMEZONE_ZO_OFFSET) as *mut timezone_object_layout;
    zend_objects_clone_members(ret_val, object);
    if php_zend_type_core::ptr_is_present((*to_orig).handle.is_null()) {
        (*to_new).handle =
            Box::into_raw(Box::new(tz_id(to_orig))) as *mut ::core::ffi::c_void;
        (*to_new).should_delete = true;
    } else {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Cannot clone uninitialized IntlTimeZone\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
    }
    ret_val
    }
}

/// TimeZone_compare_objects: == iff same zone ID (ICU
/// TimeZone::operator== compares IDs); otherwise uncomparable.
extern "C" fn timezone_compare_objects(o1: *mut zval, o2: *mut zval) -> i32 {
    unsafe {
    // ZEND_COMPARE_OBJECTS_FALLBACK: different classes / non-object
    let t1 = (*o1).u1 & 0xff;
    let t2 = (*o2).u1 & 0xff;
    if t1 != IS_OBJECT || t2 != IS_OBJECT {
        return 1; // ZEND_UNCOMPARABLE = 1? see below
    }
    let ce1 = ce_of_object(obj_of_zval(o1));
    let ce2 = ce_of_object(obj_of_zval(o2));
    if !instanceof_ce(ce1, TimeZone_ce_ptr.get()) || !instanceof_ce(ce2, TimeZone_ce_ptr.get()) {
        return 1;
    }
    let to1 = tz_fetch_no_reset(o1);
    let to2 = tz_fetch_no_reset(o2);
    if php_zend_type_core::ptr_is_absent((*to1).handle.is_null()) || php_zend_type_core::ptr_is_absent((*to2).handle.is_null()) {
        zend_throw_exception(
            ::core::ptr::null_mut(),
            b"Comparison with at least one unconstructed IntlTimeZone operand\0".as_ptr()
                as *const ::core::ffi::c_char,
            0,
        );
    } else if tz_id(to1) == tz_id(to2) {
        return 0;
    }
    1 // ZEND_UNCOMPARABLE
    }
}

extern "C" fn timezone_get_debug_info(
    object: *mut ::core::ffi::c_void,
    is_temp: *mut i32,
) -> *mut zend_array {
    unsafe {
    *is_temp = 1;
    let debug_info = _zend_new_array(8);
    let to = (object as *mut u8).sub(TIMEZONE_ZO_OFFSET) as *mut timezone_object_layout;
    let mut zv = zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    };
    if php_zend_type_core::ptr_is_absent((*to).handle.is_null()) {
        retval_bool(&mut zv, false);
        zend_hash_str_update(
            debug_info,
            b"valid\0".as_ptr() as *const ::core::ffi::c_char,
            5,
            &raw mut zv,
        );
        return debug_info;
    }
    retval_bool(&mut zv, true);
    zend_hash_str_update(
        debug_info,
        b"valid\0".as_ptr() as *const ::core::ffi::c_char,
        5,
        &raw mut zv,
    );
    let id = tz_id(to);
    retval_stringl(
        &raw mut zv,
        id.as_ptr() as *const ::core::ffi::c_char,
        id.len(),
    );
    zend_hash_str_update(
        debug_info,
        b"id\0".as_ptr() as *const ::core::ffi::c_char,
        2,
        &raw mut zv,
    );
    let (raw, dst, status) = tz_get_offset(&id, ucal_getNow(), false);
    if php_zend_type_core::value_is_positive(status) {
        return debug_info;
    }
    retval_long(&mut zv, raw as i64);
    zend_hash_str_update(
        debug_info,
        b"rawOffset\0".as_ptr() as *const ::core::ffi::c_char,
        9,
        &raw mut zv,
    );
    retval_long(&mut zv, (raw + dst) as i64);
    zend_hash_str_update(
        debug_info,
        b"currentOffset\0".as_ptr() as *const ::core::ffi::c_char,
        13,
        &raw mut zv,
    );
    debug_info
    }
}

/// timezone_register_IntlTimeZone_class()
pub fn timezone_register_IntlTimeZone_class() {
    unsafe {
    let ce = register_internal_class(
        b"IntlTimeZone\0",
        &raw const CLASS_INTLTIMEZONE_METHODS as *const zend_function_entry,
        ZEND_ACC_NOT_SERIALIZABLE,
    );
    TimeZone_ce_ptr.set(ce);
    for (name, value) in [
        (&b"DISPLAY_SHORT\0"[..], 1i64),
        (b"DISPLAY_LONG\0", 2),
        (b"DISPLAY_SHORT_GENERIC\0", 3),
        (b"DISPLAY_LONG_GENERIC\0", 4),
        (b"DISPLAY_SHORT_GMT\0", 5),
        (b"DISPLAY_LONG_GMT\0", 6),
        (b"DISPLAY_SHORT_COMMONLY_USED\0", 7),
        (b"DISPLAY_GENERIC_LOCATION\0", 8),
        (b"TYPE_ANY\0", 0),
        (b"TYPE_CANONICAL\0", 1),
        (b"TYPE_CANONICAL_LOCATION\0", 2),
    ] {
        declare_long_const(ce, name, value);
    }
    (*ce).create_object = Some(timezone_create_object);
    (*ce).default_object_handlers =
        (TIMEZONE_HANDLERS.as_ptr() as *const _) as *const ::core::ffi::c_void;
    init_handlers(
        TIMEZONE_HANDLERS.as_ptr(),
        TIMEZONE_ZO_OFFSET as i32,
        Some(timezone_free_obj),
        None,
        Some(timezone_clone_obj),
    );
    // dtor_obj stays std (memcpy'd); upstream only overrides
    // clone/compare/get_debug_info/free.
    handler_set_debug(&mut *TIMEZONE_HANDLERS.as_ptr(), timezone_get_debug_info);
    handler_set_compare(&mut *TIMEZONE_HANDLERS.as_ptr(), timezone_compare_objects);
    }
}

// ---- IntlTimeZone methods/functions ----

pub fn zim_IntlTimeZone___construct(
    _execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    {
    zend_throw_exception(
        ::core::ptr::null_mut(),
        b"An object of this type cannot be created with the new operator\0".as_ptr()
            as *const ::core::ffi::c_char,
        0,
    );
    }
}

fn parse_string_arg(
    execute_data: *mut zend_execute_data,
    spec: &[u8],
    str_: *mut *mut ::core::ffi::c_char,
    len: *mut usize,
) -> bool {
    unsafe {
    zend_parse_parameters(
        num_args(execute_data),
        spec.as_ptr() as *const ::core::ffi::c_char,
        str_,
        len,
    ) != FAILURE
    }
}

fn bytes_of(s: *const ::core::ffi::c_char, len: usize) -> Vec<u8> {
    unsafe {
    ::core::slice::from_raw_parts(s as *const u8, len).to_vec()
    }
}
#[no_mangle]

pub fn zif_intltz_create_time_zone(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut str_id: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut str_id_len: usize = 0;
    reset_global_error();
    if !parse_string_arg(execute_data, b"s\0", &raw mut str_id, &raw mut str_id_len) {
        return;
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    let bytes = bytes_of(str_id, str_id_len);
    if utf8_to_utf16_status(&bytes, &raw mut status).is_none() {
        intl_error_set(
            ::core::ptr::null_mut(),
            status,
            b"could not convert time zone id to UTF-16\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_null(&mut *(return_value));
        return;
    }
    let id = tz_create_id(&String::from_utf8_lossy(&bytes));
    timezone_object_construct(id, return_value);
    }
}
#[no_mangle]

pub fn zif_intltz_from_date_time_zone(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut zv_timezone: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"O\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut zv_timezone,
        php_date_get_timezone_ce(),
    ) == FAILURE
    {
        return;
    }
    let obj = obj_of_zval(zv_timezone) as *mut u8;
    let base = obj.sub(32);
    if *base == 0 {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"DateTimeZone object is unconstructed\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    let type_ = *(base.add(4) as *const i32);
    match convert_datetimezone_id(type_, base, false, ::core::ptr::null_mut()) {
        Some(id) => timezone_object_construct(id, return_value),
        None => retval_null(&mut *(return_value)),
    }
    }
}
#[no_mangle]

pub fn zif_intltz_create_default(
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
    // TimeZone::createDefault(): ICU default zone (measured:
    // does not follow date_default_timezone_set).
    let mut status: UErrorCode = U_ZERO_ERROR;
    let out = icu_utf16_call(
        |buf, cap, st| ucal_getDefaultTimeZone(buf, cap, st),
        &raw mut status,
    );
    timezone_object_construct(utf16_to_string(&out), return_value);
    }
}
#[no_mangle]

pub fn zif_intltz_get_gmt(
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
    timezone_object_construct("GMT".to_string(), return_value);
    }
}
#[no_mangle]

pub fn zif_intltz_get_unknown(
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
    timezone_object_construct("Etc/Unknown".to_string(), return_value);
    }
}
#[no_mangle]

pub fn zif_intltz_create_enumeration(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut arg: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"|z\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut arg,
    ) == FAILURE
    {
        return;
    }
    let (mut timezone, mut timezone_shift, mut is_null) =
        (::core::ptr::null_mut::<zend_string>(), 0i64, true);
    if php_zend_type_core::ptr_is_present(arg.is_null()) {
        let z = zval_deref(arg);
        match (*z).u1 & 0xff {
            IS_NULL => {}
            IS_STRING => {
                timezone = (*z).value.str_0;
                is_null = false;
            }
            IS_LONG => {
                timezone_shift = (*z).value.lval;
                is_null = false;
            }
            _ => {
                zend_argument_type_error(
                    1,
                    b"must be of type string|int|null, %s given\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    zend_zval_value_name(z),
                );
                return;
            }
        }
    }
    let ids: Vec<String> = if is_null {
        let mut st: UErrorCode = U_ZERO_ERROR;
        enum_to_vec(ucal_openTimeZones(&raw mut st))
    } else if php_zend_type_core::ptr_is_present(timezone.is_null()) {
        let country = std::ffi::CString::new(bytes_of(zstr_val(timezone), zstr_len(timezone)))
            .unwrap_or_default();
        let mut st: UErrorCode = U_ZERO_ERROR;
        enum_to_vec(ucal_openCountryTimeZones(country.as_ptr(), &raw mut st))
    } else {
        if !crate::intl_core::int32_arg_valid(timezone_shift) {
            zend_argument_value_error(
                1,
                b"must be between %d and %d\0".as_ptr() as *const ::core::ffi::c_char,
                i32::MIN,
                i32::MAX,
            );
            return;
        }
        let mut st: UErrorCode = U_ZERO_ERROR;
        let all = enum_to_vec(ucal_openTimeZones(&raw mut st));
        all.into_iter()
            .filter(|id| tz_raw_offset(id) == timezone_shift as i32)
            .collect()
    };
    intl_iterator_from_strings(ids, return_value);
    }
}
#[no_mangle]

pub fn zif_intltz_count_equivalent_ids(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut str_id: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut str_id_len: usize = 0;
    reset_global_error();
    if !parse_string_arg(execute_data, b"s\0", &raw mut str_id, &raw mut str_id_len) {
        return;
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    let bytes = bytes_of(str_id, str_id_len);
    if utf8_to_utf16_status(&bytes, &raw mut status).is_none() {
        intl_error_set(
            ::core::ptr::null_mut(),
            status,
            b"could not convert time zone id to UTF-16\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    let n = tz_equivalent_ids(&String::from_utf8_lossy(&bytes)).len();
    retval_long(&mut *(return_value), n as i64);
    }
}
#[no_mangle]

pub fn zif_intltz_create_time_zone_id_enumeration(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut zone_type: i64 = 0;
    let mut region: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut region_len: usize = 0;
    let mut offset_arg: i64 = 0;
    let mut arg3isnull = true;
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"l|s!l!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut zone_type,
        &raw mut region,
        &raw mut region_len,
        &raw mut offset_arg,
        &raw mut arg3isnull,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::value_is_nonzero(zone_type) && php_zend_type_core::value_is_not_one(zone_type) && zone_type != 2 {
        zend_argument_value_error(
            1,
            b"must be one of IntlTimeZone::TYPE_ANY, IntlTimeZone::TYPE_CANONICAL, or IntlTimeZone::TYPE_CANONICAL_LOCATION\0"
                .as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    let mut offset: i32 = 0;
    let mut offsetp: *const i32 = ::core::ptr::null();
    if !arg3isnull {
        if !crate::intl_core::int32_arg_valid(offset_arg) {
            zend_argument_value_error(
                3,
                b"must be between %d and %d\0".as_ptr() as *const ::core::ffi::c_char,
                i32::MIN,
                i32::MAX,
            );
            return;
        }
        offset = offset_arg as i32;
        offsetp = &raw const offset;
    }
    let region_c;
    let region_ptr = if php_zend_type_core::ptr_is_absent(region.is_null()) {
        ::core::ptr::null()
    } else {
        region_c = std::ffi::CString::new(bytes_of(region, region_len)).unwrap_or_default();
        region_c.as_ptr()
    };
    let mut uec: UErrorCode = U_ZERO_ERROR;
    let en = ucal_openTimeZoneIDEnumeration(zone_type as i32, region_ptr, offsetp, &raw mut uec);
    if check_status_plain(uec, b"error obtaining time zone id enumeration\0", return_value) {
        if php_zend_type_core::ptr_is_present(en.is_null()) {
            uenum_close(en);
        }
        return;
    }
    intl_iterator_from_strings(enum_to_vec(en), return_value);
    }
}
#[no_mangle]

pub fn zif_intltz_get_canonical_id(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut str_id: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut str_id_len: usize = 0;
    let mut is_systemid: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"s|z\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut str_id,
        &raw mut str_id_len,
        &raw mut is_systemid,
    ) == FAILURE
    {
        return;
    }
    let bytes = bytes_of(str_id, str_id_len);
    let mut status: UErrorCode = U_ZERO_ERROR;
    if utf8_to_utf16_status(&bytes, &raw mut status).is_none() {
        intl_error_set(
            ::core::ptr::null_mut(),
            status,
            b"could not convert time zone id to UTF-16\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    let (canon, is_system, status) = tz_canonical_id(&String::from_utf8_lossy(&bytes));
    if check_status_plain(status, b"error obtaining canonical ID\0", return_value) {
        return;
    }
    let canon = canon.unwrap_or_default();
    retval_stringl(
        return_value,
        canon.as_ptr() as *const ::core::ffi::c_char,
        canon.len(),
    );
    if php_zend_type_core::ptr_is_present(is_systemid.is_null()) {
        try_assign_ref_bool(is_systemid, is_system);
    }
    }
}
#[no_mangle]

pub fn zif_intltz_get_region(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut str_id: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut str_id_len: usize = 0;
    reset_global_error();
    if !parse_string_arg(execute_data, b"s\0", &raw mut str_id, &raw mut str_id_len) {
        return;
    }
    let bytes = bytes_of(str_id, str_id_len);
    let mut status: UErrorCode = U_ZERO_ERROR;
    if utf8_to_utf16_status(&bytes, &raw mut status).is_none() {
        intl_error_set(
            ::core::ptr::null_mut(),
            status,
            b"could not convert time zone id to UTF-16\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    match tz_region(&String::from_utf8_lossy(&bytes)) {
        Some(region) => retval_stringl(
            return_value,
            region.as_ptr() as *const ::core::ffi::c_char,
            region.len(),
        ),
        None => {
            // TimeZone::getRegion fails with U_ILLEGAL_ARGUMENT_ERROR
            check_status_plain(
                U_ILLEGAL_ARGUMENT_ERROR,
                b"error obtaining region\0",
                return_value,
            );
        }
    }
    }
}
#[no_mangle]

pub fn zif_intltz_get_tz_data_version(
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
    let mut status: UErrorCode = U_ZERO_ERROR;
    let res = ucal_getTZDataVersion(&raw mut status);
    if check_status_plain(status, b"error obtaining time zone data version\0", return_value) {
        return;
    }
    retval_stringl(return_value, res, libc_strlen(res));
    }
}
#[no_mangle]

pub fn zif_intltz_get_equivalent_id(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut str_id: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut str_id_len: usize = 0;
    let mut index: i64 = 0;
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"sl\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut str_id,
        &raw mut str_id_len,
        &raw mut index,
    ) == FAILURE
    {
        return;
    }
    if !crate::intl_core::int32_arg_valid(index) {
        zend_argument_value_error(
            2,
            b"must be between %d and %d\0".as_ptr() as *const ::core::ffi::c_char,
            i32::MIN,
            i32::MAX,
        );
        return;
    }
    let bytes = bytes_of(str_id, str_id_len);
    let mut status: UErrorCode = U_ZERO_ERROR;
    if utf8_to_utf16_status(&bytes, &raw mut status).is_none() {
        intl_error_set(
            ::core::ptr::null_mut(),
            status,
            b"could not convert time zone id to UTF-16\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    let ids = tz_equivalent_ids(&String::from_utf8_lossy(&bytes));
    let result = if php_zend_type_core::value_is_nonnegative(index) && (index as usize) < ids.len() {
        ids[index as usize].clone()
    } else {
        String::new()
    };
    retval_stringl(
        return_value,
        result.as_ptr() as *const ::core::ffi::c_char,
        result.len(),
    );
    }
}
#[no_mangle]

pub fn zif_intltz_get_iana_id(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut str_id: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut str_id_len: usize = 0;
    reset_global_error();
    if !parse_string_arg(execute_data, b"s\0", &raw mut str_id, &raw mut str_id_len) {
        return;
    }
    let bytes = bytes_of(str_id, str_id_len);
    let mut status: UErrorCode = U_ZERO_ERROR;
    let Some(u) = utf8_to_utf16_status(&bytes, &raw mut status) else {
        intl_error_set(
            ::core::ptr::null_mut(),
            status,
            b"could not convert time zone id to UTF-16\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    };
    let out = icu_utf16_call(
        |buf, cap, st| ucal_getIanaTimeZoneID(u.as_ptr(), u.len() as i32, buf, cap, st),
        &raw mut status,
    );
    if check_status_plain(status, b"error obtaining IANA ID\0", return_value) {
        return;
    }
    let s = utf16_to_string(&out);
    retval_stringl(return_value, s.as_ptr() as *const ::core::ffi::c_char, s.len());
    }
}
#[no_mangle]


pub fn zif_intltz_get_id(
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
        TimeZone_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let to = tz_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(to.is_null()) {
        return;
    }
    let id = tz_id(to);
    retval_stringl(return_value, id.as_ptr() as *const ::core::ffi::c_char, id.len());
    }
}
#[no_mangle]

pub fn zif_intltz_use_daylight_time(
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
        TimeZone_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let to = tz_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(to.is_null()) {
        return;
    }
    retval_bool(&mut *(return_value), tz_use_daylight(&tz_id(to)));
    }
}
#[no_mangle]

pub fn zif_intltz_get_offset(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut date: f64 = 0.0;
    let mut local = false;
    let mut raw_arg: *mut zval = ::core::ptr::null_mut();
    let mut dst_arg: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Odbzz\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        TimeZone_ce_ptr.get(),
        &raw mut date,
        &raw mut local,
        &raw mut raw_arg,
        &raw mut dst_arg,
    ) == FAILURE
    {
        return;
    }
    let to = tz_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(to.is_null()) {
        return;
    }
    let (raw, dst, status) = if date.is_finite() { tz_get_offset(&tz_id(to), date, local) } else { (0, 0, U_ILLEGAL_ARGUMENT_ERROR) };
    (*to).err.code = status;
    if check_status(to as *mut intl_object_layout, b"error obtaining offset\0", return_value) {
        return;
    }
    try_assign_ref_long(raw_arg, raw as i64);
    try_assign_ref_long(dst_arg, dst as i64);
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_intltz_get_raw_offset(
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
        TimeZone_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let to = tz_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(to.is_null()) {
        return;
    }
    retval_long(&mut *(return_value), tz_raw_offset(&tz_id(to)) as i64);
    }
}
#[no_mangle]

pub fn zif_intltz_has_same_rules(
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
        TimeZone_ce_ptr.get(),
        &raw mut other_object,
        TimeZone_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let to = tz_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(to.is_null()) {
        return;
    }
    let other_to = tz_fetch_no_reset(other_object);
    if php_zend_type_core::ptr_is_absent((*other_to).handle.is_null()) {
        intl_errors_set(
            &raw mut (*to).err,
            U_ILLEGAL_ARGUMENT_ERROR,
            b"The second IntlTimeZone is unconstructed\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    // TimeZone::hasSameRules measured equivalent to: same
    // canonical system ID, or identical custom ID.
    let a = tz_id(to);
    let b = tz_id(other_to);
    let same = if a == b {
        true
    } else {
        let (ca, sa, _) = tz_canonical_id(&a);
        let (cb, sb, _) = tz_canonical_id(&b);
        sa && sb && ca.is_some() && ca == cb
    };
    retval_bool(&mut *(return_value), same);
    }
}
#[no_mangle]

pub fn zif_intltz_get_display_name(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut daylight = false;
    let mut display_type: i64 = 2; // TimeZone::LONG
    let mut locale_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut dummy: usize = 0;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"O|bls!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        TimeZone_ce_ptr.get(),
        &raw mut daylight,
        &raw mut display_type,
        &raw mut locale_str,
        &raw mut dummy,
    ) == FAILURE
    {
        return;
    }
    let to = tz_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(to.is_null()) {
        return;
    }
    if !(1..=8).contains(&display_type) {
        intl_errors_set(
            &raw mut (*to).err,
            U_ILLEGAL_ARGUMENT_ERROR,
            b"wrong display type\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    if php_zend_type_core::ptr_is_absent(locale_str.is_null()) {
        locale_str = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    let id = tz_id(to);
    let result = tz_display_name(&id, daylight, display_type, locale_str);
    retval_stringl(
        return_value,
        result.as_ptr() as *const ::core::ffi::c_char,
        result.len(),
    );
    }
}

/// TimeZone::getDisplayName via ICU C API: specific names from
/// ucal_getTimeZoneDisplayName (zone strings), generic/location
/// from udat patterns v/vvvv/VVVV, GMT styles from offset.
pub fn tz_display_name(
    id: &str,
    daylight: bool,
    style: i64,
    locale: *const ::core::ffi::c_char,
) -> String {
    unsafe {
    match style {
        1 | 2 | 7 => {
            // SHORT / LONG / SHORT_COMMONLY_USED
            let cal = open_cal_for_zone(id, locale);
            if php_zend_type_core::ptr_is_absent(cal.is_null()) {
                return String::new();
            }
            let type_ = match (style, daylight) {
                (2, false) => 0, // UCAL_STANDARD
                (2, true) => 2,  // UCAL_DST
                (_, false) => 1, // UCAL_SHORT_STANDARD
                (_, true) => 3,  // UCAL_SHORT_DST
            };
            let mut status: UErrorCode = U_ZERO_ERROR;
            let out = icu_utf16_call(
                |buf, cap, st| ucal_getTimeZoneDisplayName(cal, type_, locale, buf, cap, st),
                &raw mut status,
            );
            ucal_close(cal);
            utf16_to_string(&out)
        }
        3 | 4 | 8 => {
            let pattern: &[u16] = match style {
                3 => &[b'v' as u16],
                4 => &[b'v' as u16, b'v' as u16, b'v' as u16, b'v' as u16],
                _ => &[b'V' as u16, b'V' as u16, b'V' as u16, b'V' as u16],
            };
            // Custom GMT zone with daylight: generic name uses
            // raw+savings offset zone (measured GMT+02 -> GMT+3).
            let eff_id = if daylight && id.starts_with("GMT") && !tz_use_daylight(id) {
                let off = tz_raw_offset(id) + tz_dst_savings(id);
                format_gmt_id(off)
            } else {
                id.to_string()
            };
            let u = utf8_to_utf16(eff_id.as_bytes()).unwrap_or_default();
            let mut status: UErrorCode = U_ZERO_ERROR;
            let fmt = udat_open(
                -2, // UDAT_PATTERN
                -2,
                locale,
                u.as_ptr(),
                u.len() as i32,
                pattern.as_ptr(),
                pattern.len() as i32,
                &raw mut status,
            );
            if php_zend_type_core::ptr_is_absent(fmt.is_null()) {
                return String::new();
            }
            let out = icu_utf16_call(
                |buf, cap, st| {
                    udat_format(fmt, 1705320000000.0, buf, cap, ::core::ptr::null_mut(), st)
                },
                &raw mut status,
            );
            udat_close(fmt);
            utf16_to_string(&out)
        }
        5 | 6 => {
            let mut off = tz_raw_offset(id);
            if daylight && tz_use_daylight(id) {
                off += tz_dst_savings(id);
            }
            if style == 5 {
                // SHORT_GMT: -0500
                let sign = if php_zend_type_core::value_is_negative(off) { '-' } else { '+' };
                let a = off.abs() / 1000;
                format!("{}{:02}{:02}", sign, a / 3600, (a % 3600) / 60)
            } else if php_zend_type_core::value_is_zero(off) {
                "GMT".to_string()
            } else {
                let sign = if php_zend_type_core::value_is_negative(off) { '-' } else { '+' };
                let a = off.abs() / 1000;
                if a % 60 == 0 {
                    format!("GMT{}{:02}:{:02}", sign, a / 3600, (a % 3600) / 60)
                } else {
                    format!(
                        "GMT{}{:02}:{:02}:{:02}",
                        sign,
                        a / 3600,
                        (a % 3600) / 60,
                        a % 60
                    )
                }
            }
        }
        _ => String::new(),
    }
    }
}

pub fn format_gmt_id(offset_ms: i32) -> String {
    let sign = if php_zend_type_core::value_is_negative(offset_ms) { '-' } else { '+' };
    let a = offset_ms.abs() / 1000;
    if a % 60 == 0 {
        format!("GMT{}{:02}:{:02}", sign, a / 3600, (a % 3600) / 60)
    } else {
        format!(
            "GMT{}{:02}:{:02}:{:02}",
            sign,
            a / 3600,
            (a % 3600) / 60,
            a % 60
        )
    }
}
#[no_mangle]

pub fn zif_intltz_get_dst_savings(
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
        TimeZone_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let to = tz_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(to.is_null()) {
        return;
    }
    retval_long(&mut *(return_value), tz_dst_savings(&tz_id(to)) as i64);
    }
}
#[no_mangle]

pub fn zif_intltz_to_date_time_zone(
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
        TimeZone_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let to = tz_fetch_constructed(object);
    if php_zend_type_core::ptr_is_absent(to.is_null()) {
        return;
    }
    if !convert_to_datetimezone(&tz_id(to), &raw mut (*to).err, return_value) {
        retval_bool(&mut *(return_value), false);
    }
    }
}
#[no_mangle]

pub fn zif_intltz_get_error_code(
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
        TimeZone_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let to = tz_fetch_no_reset(object);
    retval_long(&mut *(return_value), (*to).err.code as i64);
    }
}
#[no_mangle]

pub fn zif_intltz_get_error_message(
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
        TimeZone_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let to = tz_fetch_no_reset(object);
    let message = intl_error_get_message(&raw mut (*to).err);
    retval_str(return_value, message);
    }
}
#[no_mangle]

pub fn zif_intltz_get_windows_id(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut id: *mut zend_string = ::core::ptr::null_mut();
    if zend_parse_parameters(
        num_args(execute_data),
        b"S\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut id,
    ) == FAILURE
    {
        return;
    }
    let bytes = bytes_of(zstr_val(id), zstr_len(id));
    let mut error: UErrorCode = U_ZERO_ERROR;
    let Some(u) = utf8_to_utf16_status(&bytes, &raw mut error) else {
        intl_error_set(
            ::core::ptr::null_mut(),
            error,
            b"could not convert time zone id to UTF-16\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    };
    let out = icu_utf16_call(
        |buf, cap, st| ucal_getWindowsTimeZoneID(u.as_ptr(), u.len() as i32, buf, cap, st),
        &raw mut error,
    );
    if check_status_plain(error, b"Unable to get timezone from windows ID\0", return_value) {
        return;
    }
    if out.is_empty() {
        intl_error_set(
            ::core::ptr::null_mut(),
            U_ILLEGAL_ARGUMENT_ERROR,
            b"unknown system timezone\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    let s = utf16_to_string(&out);
    retval_stringl(return_value, s.as_ptr() as *const ::core::ffi::c_char, s.len());
    }
}
#[no_mangle]

pub fn zif_intltz_get_id_for_windows_id(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut win_id: *mut zend_string = ::core::ptr::null_mut();
    let mut region: *mut zend_string = ::core::ptr::null_mut();
    if zend_parse_parameters(
        num_args(execute_data),
        b"S|S!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut win_id,
        &raw mut region,
    ) == FAILURE
    {
        return;
    }
    let bytes = bytes_of(zstr_val(win_id), zstr_len(win_id));
    let mut error: UErrorCode = U_ZERO_ERROR;
    let Some(u) = utf8_to_utf16_status(&bytes, &raw mut error) else {
        intl_error_set(
            ::core::ptr::null_mut(),
            error,
            b"could not convert time zone id to UTF-16\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    };
    let region_c;
    let region_ptr = if php_zend_type_core::ptr_is_absent(region.is_null()) {
        ::core::ptr::null()
    } else {
        region_c =
            std::ffi::CString::new(bytes_of(zstr_val(region), zstr_len(region))).unwrap_or_default();
        region_c.as_ptr()
    };
    let out = icu_utf16_call(
        |buf, cap, st| {
            ucal_getTimeZoneIDForWindowsID(u.as_ptr(), u.len() as i32, region_ptr, buf, cap, st)
        },
        &raw mut error,
    );
    if check_status_plain(error, b"unable to get windows ID for timezone\0", return_value) {
        return;
    }
    if out.is_empty() {
        intl_error_set(
            ::core::ptr::null_mut(),
            U_ILLEGAL_ARGUMENT_ERROR,
            b"unknown windows timezone\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    let s = utf16_to_string(&out);
    retval_stringl(return_value, s.as_ptr() as *const ::core::ffi::c_char, s.len());
    }
}

// ---- IntlIterator (common_enum.cpp) ----
//
// zend_object_iterator { zend_object std; zval data;
//   const zend_object_iterator_funcs *funcs; zend_ulong index; }
// zoi_with_current { zend_object_iterator zoi; zval current;
//   zval wrapping_obj; void (*destroy_it)(...); }
// data holds a boxed StringEnum { items, pos }.

pub struct StringEnum {
    pub items: Vec<String>,
    pub pos: usize,
}

#[repr(C)]
pub struct zend_object_iterator_layout {
    pub std_: [u8; 56],
    pub data: zval,
    pub funcs: *const zend_object_iterator_funcs_layout,
    pub index: u64,
}
#[repr(C)]
pub struct zoi_with_current_layout {
    pub zoi: zend_object_iterator_layout,
    pub current: zval,
    pub wrapping_obj: zval,
    pub destroy_it: php_zend_layout::OptRustFn1<*mut zend_object_iterator_layout, ()>,
}
#[repr(C)]
pub struct zend_object_iterator_funcs_layout {
    pub dtor: php_zend_layout::OptRustFn1<*mut zend_object_iterator_layout, ()>,
    pub valid: php_zend_layout::OptRustFn1<*mut zend_object_iterator_layout, i32>,
    pub get_current_data:
        php_zend_layout::OptRustFn1<*mut zend_object_iterator_layout, *mut zval>,
    pub get_current_key:
        php_zend_layout::OptRustFn2<*mut zend_object_iterator_layout, *mut zval, ()>,
    pub move_forward: php_zend_layout::OptRustFn1<*mut zend_object_iterator_layout, ()>,
    pub rewind: php_zend_layout::OptRustFn1<*mut zend_object_iterator_layout, ()>,
    pub invalidate_current: php_zend_layout::OptRustFn1<*mut zend_object_iterator_layout, ()>,
    pub get_gc: php_zend_layout::OptRustFn3<*mut zend_object_iterator_layout, *mut *mut zval, *mut i32, *mut zend_array>,
}

pub fn zoi_with_current_dtor(iter: *mut zend_object_iterator_layout) {
    unsafe {
    let zoi = iter as *mut zoi_with_current_layout;
    if (*zoi).current.u1 & 0xff != IS_UNDEF {
        zval_ptr_dtor(&raw mut (*zoi).current);
    }
    if let Some(destroy) = (*zoi).destroy_it {
        destroy(iter);
    }
    zval_ptr_dtor(&raw mut (*zoi).wrapping_obj);
    // zend_iterator_dtor frees the iterator struct itself? The
    // engine calls funcs->dtor then efree(iter) via
    // zend_object_iterator_dtor... upstream zoi_with_current_dtor
    // does not efree; the std object free does.
    }
}
pub fn zoi_with_current_valid(iter: *mut zend_object_iterator_layout) -> i32 {
    let zoi = iter as *mut zoi_with_current_layout;
    if php_zend_helpers::ptr_mut(zoi).current.u1 & 0xff == IS_UNDEF {
        FAILURE
    } else {
        SUCCESS
    }
    }
pub fn zoi_with_current_get_current_data(
    iter: *mut zend_object_iterator_layout,
) -> *mut zval {
    let zoi = iter as *mut zoi_with_current_layout;
    &raw mut php_zend_helpers::ptr_mut(zoi).current
    }
pub fn zoi_with_current_invalidate_current(
    iter: *mut zend_object_iterator_layout,
) {
    unsafe {
    let zoi = iter as *mut zoi_with_current_layout;
    if (*zoi).current.u1 & 0xff != IS_UNDEF {
        zval_ptr_dtor(&raw mut (*zoi).current);
        (*zoi).current.u1 = IS_UNDEF;
    }
    }
}
pub fn zoi_with_current_get_gc(
    iter: *mut zend_object_iterator_layout,
    table: *mut *mut zval,
    n: *mut i32,
) -> *mut zend_array {
    let zoi = iter as *mut zoi_with_current_layout;
    php_zend_helpers::ptr_write(table, &raw mut php_zend_helpers::ptr_mut(zoi).wrapping_obj);
    php_zend_helpers::ptr_write(n, 1);
    ::core::ptr::null_mut()
    }

pub use crate::ext_intl_stage5_calendar::cal_fetch_no_reset as iterator_fetch_no_check;

fn string_enum_move_forward(iter: *mut zend_object_iterator_layout) {
    unsafe {
    let zoi = iter as *mut zoi_with_current_layout;
    zoi_with_current_invalidate_current(iter);
    let se = (*iter).data.value.ptr as *mut StringEnum;
    if (*se).pos < (*se).items.len() {
        let s = (&(*se).items)[(*se).pos].clone();
        (*se).pos += 1;
        retval_stringl(
            &raw mut (*zoi).current,
            s.as_ptr() as *const ::core::ffi::c_char,
            s.len(),
        );
    }
    }
}
fn string_enum_rewind(iter: *mut zend_object_iterator_layout) {
    unsafe {
    let zoi = iter as *mut zoi_with_current_layout;
    if (*zoi).current.u1 & 0xff != IS_UNDEF {
        zoi_with_current_invalidate_current(iter);
    }
    let se = (*iter).data.value.ptr as *mut StringEnum;
    (*se).pos = 0;
    string_enum_move_forward(iter);
    }
}
fn string_enum_destroy_it(iter: *mut zend_object_iterator_layout) {
    unsafe {
    let se = (*iter).data.value.ptr as *mut StringEnum;
    if php_zend_type_core::ptr_is_present(se.is_null()) {
        drop(Box::from_raw(se));
    }
    }
}

static STRING_ENUM_FUNCS: zend_object_iterator_funcs_layout =
    zend_object_iterator_funcs_layout {
        dtor: Some(zoi_with_current_dtor),
        valid: Some(zoi_with_current_valid),
        get_current_data: Some(zoi_with_current_get_current_data),
        get_current_key: None,
        move_forward: Some(string_enum_move_forward),
        rewind: Some(string_enum_rewind),
        invalidate_current: Some(zoi_with_current_invalidate_current),
        get_gc: Some(zoi_with_current_get_gc),
    };

/// IntlIterator_from_StringEnumeration
pub fn intl_iterator_from_strings(items: Vec<String>, object: *mut zval) {
    unsafe {
    object_init_ex(object, IntlIterator_ce_ptr.get());
    let ii = iterator_fetch_no_check(object);
    let iter = _emalloc(::core::mem::size_of::<zoi_with_current_layout>())
        as *mut zoi_with_current_layout;
    ::core::ptr::write_bytes(iter as *mut u8, 0, ::core::mem::size_of::<zoi_with_current_layout>());
    zend_iterator_init(iter as *mut ::core::ffi::c_void);
    (*iter).zoi.data.value.ptr =
        Box::into_raw(Box::new(StringEnum { items, pos: 0 })) as *mut ::core::ffi::c_void;
    (*iter).zoi.data.u1 = 11; // IS_PTR
    (*iter).zoi.funcs = &raw const STRING_ENUM_FUNCS;
    (*iter).zoi.index = 0;
    (*iter).destroy_it = Some(string_enum_destroy_it);
    zval_obj_copy(&raw mut (*iter).wrapping_obj, obj_of_zval(object));
    (*iter).current.u1 = IS_UNDEF;
    (*ii).handle = iter as *mut ::core::ffi::c_void;
    }
}

fn intliterator_dtor_obj(object: *mut ::core::ffi::c_void) {
    unsafe {
    let ii = (object as *mut u8).sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
    if php_zend_type_core::ptr_is_present((*ii).handle.is_null()) {
        // OBJ_RELEASE(&ii->iterator->std)
        let iter = (*ii).handle as *mut u8;
        let rc = iter as *mut u32;
        *rc -= 1;
        if *rc == 0 {
            // zend_object_std_dtor equivalent via handlers free:
            // iterator std handlers free_obj is zend_object_iterator
            // free which calls funcs->dtor + efree.
            let handlers = *((iter.add(24)) as *const *const zend_object_handlers);
            if let Some(free) = (*handlers).free_obj {
                free(iter as *mut ::core::ffi::c_void);
            }
        }
        (*ii).handle = ::core::ptr::null_mut();
    }
    }
}
fn intliterator_free_obj(object: *mut ::core::ffi::c_void) {
    unsafe {
    let ii = (object as *mut u8).sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
    intl_error_reset(&raw mut (*ii).err as *mut intl_error);
    zend_object_std_dtor(object);
    }
}
extern "C" fn intliterator_get_gc(
    object: *mut ::core::ffi::c_void,
    table: *mut *mut zval,
    n: *mut i32,
) -> *mut zend_array {
    let ii = (object as *mut u8).wrapping_sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
    if php_zend_type_core::ptr_is_absent(php_zend_helpers::ptr_mut(ii).handle.is_null()) {
        php_zend_helpers::ptr_write(table, ::core::ptr::null_mut());
        php_zend_helpers::ptr_write(n, 0);
        return ::core::ptr::null_mut();
    }
    // Delegate to the iterator's get_gc (wrapping object zval),
    // so the object<->iterator cycle is collectable.
    zoi_with_current_get_gc(
        php_zend_helpers::ptr_mut(ii).handle as *mut zend_object_iterator_layout,
        table,
        n,
    )
    }
pub fn intliterator_create_object(
    ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let obj = alloc_object(INTL_OBJECT_SIZE, INTL_OBJECT_ZO_OFFSET, ce);
    let ii = obj as *mut intl_object_layout;
    intl_error_init(&raw mut (*ii).err);
    (*ii).handle = ::core::ptr::null_mut();
    let zo = obj.add(INTL_OBJECT_ZO_OFFSET);
    set_handlers(zo, (INTLITERATOR_HANDLERS.as_ptr() as *const _));
    zo as *mut ::core::ffi::c_void
    }
}
fn intliterator_get_iterator(
    _ce: *mut zend_class_entry,
    object: *mut zval,
    by_ref: i32,
) -> *mut ::core::ffi::c_void {
    {
    if php_zend_type_core::value_is_nonzero(by_ref) {
        zend_throw_exception(
            ::core::ptr::null_mut(),
            b"Iteration by reference is not supported\0".as_ptr() as *const ::core::ffi::c_char,
            0,
        );
        return ::core::ptr::null_mut();
    }
    let ii = iterator_fetch_no_check(object);
    if php_zend_type_core::ptr_is_absent(php_zend_helpers::ptr_mut_c(ii).handle.is_null()) {
        zend_throw_exception(
            ::core::ptr::null_mut(),
            b"The IntlIterator is not properly constructed\0".as_ptr()
                as *const ::core::ffi::c_char,
            0,
        );
        return ::core::ptr::null_mut();
    }
    let iter = php_zend_helpers::ptr_mut_c(ii).handle as *mut u8;
    let rc = iter as *mut u32;
    *php_zend_helpers::ptr_mut_c(rc) += 1; // GC_ADDREF
    iter as *mut ::core::ffi::c_void
    }
}

/// intl_register_common_symbols (IntlIterator part; constants
/// already registered in stage 1).
pub fn intl_register_intliterator_class() {
    unsafe {
    // register_class_IntlIterator(zend_ce_iterator.get())
    let mut ce: zend_class_entry = ::core::mem::zeroed();
    ce.name = interned(b"IntlIterator\0");
    ce.default_object_handlers = &raw const std_object_handlers as *const ::core::ffi::c_void;
    ce.builtin_functions =
        &raw const CLASS_INTLITERATOR_METHODS as *const zend_function_entry;
    let class_entry = zend_register_internal_class_with_flags(
        &raw mut ce,
        ::core::ptr::null_mut(),
        ZEND_ACC_NOT_SERIALIZABLE,
    );
    zend_class_implements(class_entry, 1, zend_ce_iterator.get());
    IntlIterator_ce_ptr.set(class_entry);
    (*class_entry).create_object = Some(intliterator_create_object);
    (*class_entry).default_object_handlers =
        (INTLITERATOR_HANDLERS.as_ptr() as *const _) as *const ::core::ffi::c_void;
    // ce->get_iterator @392
    *((class_entry as *mut u8).add(392)
        as *mut php_zend_layout::OptRustFn3<*mut zend_class_entry, *mut zval, i32, *mut ::core::ffi::c_void>) = Some(intliterator_get_iterator);
    init_handlers(
        INTLITERATOR_HANDLERS.as_ptr(),
        INTL_OBJECT_ZO_OFFSET as i32,
        Some(intliterator_free_obj),
        Some(intliterator_dtor_obj),
        None,
    );
    handler_set_get_gc(&mut *INTLITERATOR_HANDLERS.as_ptr(), intliterator_get_gc);
    }
}

fn iterator_fetch_constructed(
    execute_data: *mut zend_execute_data,
) -> *mut intl_object_layout {
    unsafe {
    let this = this_ptr(execute_data);
    let ii = iterator_fetch_no_check(this);
    if php_zend_type_core::ptr_is_absent((*ii).handle.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Found unconstructed IntlIterator\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut();
    }
    ii
    }
}

pub fn zim_IntlIterator_current(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let ii = iterator_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(ii.is_null()) {
        return;
    }
    let iter = (*ii).handle as *mut zend_object_iterator_layout;
    let data = zoi_with_current_get_current_data(iter);
    if php_zend_type_core::ptr_is_present(data.is_null()) {
        // RETURN_COPY_DEREF
        let data = zval_deref(data);
        *return_value = *data;
        z_try_addref(return_value);
    }
    }
}

pub fn zim_IntlIterator_key(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let ii = iterator_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(ii.is_null()) {
        return;
    }
    let iter = (*ii).handle as *mut zend_object_iterator_layout;
    retval_long(&mut *(return_value), (*iter).index as i64);
    }
}

pub fn zim_IntlIterator_next(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    unsafe {
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let ii = iterator_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(ii.is_null()) {
        return;
    }
    let iter = (*ii).handle as *mut zend_object_iterator_layout;
    string_enum_move_forward(iter);
    (*iter).index += 1;
    }
}

pub fn zim_IntlIterator_rewind(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    unsafe {
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let ii = iterator_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(ii.is_null()) {
        return;
    }
    let iter = (*ii).handle as *mut zend_object_iterator_layout;
    string_enum_rewind(iter);
    }
}

pub fn zim_IntlIterator_valid(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let ii = iterator_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(ii.is_null()) {
        return;
    }
    let iter = (*ii).handle as *mut zend_object_iterator_layout;
    retval_bool(&mut *(return_value), zoi_with_current_valid(iter) == SUCCESS);
    }
}

/// Accessor for IntlPartsIterator registration (stage 6):
/// subclass shares IntlIterator handlers.
pub fn intliterator_handlers_ptr() -> *const zend_object_handlers {
    (INTLITERATOR_HANDLERS.as_ptr() as *const _)
}
