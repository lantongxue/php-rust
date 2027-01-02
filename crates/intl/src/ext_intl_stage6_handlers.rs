use crate::ext_intl_intl_error::IntlException_ce_ptr;
// Round 523 stage 6: ResourceBundle + IntlDatePatternGenerator
// + Spoofchecker hand translations.
// - resourcebundle/resourcebundle.c + resourcebundle_class.c +
//   resourcebundle_iterator.c (C, ICU ures_* C API).
// - dateformat/datepatterngenerator_class.cpp +
//   datepatterngenerator_methods.cpp (C++ ICU
//   DateTimePatternGenerator -> udatpg_* C API; getBestPattern
//   runs udatpg_getSkeleton then udatpg_getBestPattern, like
//   upstream getSkeleton()+getBestPattern()).
// - spoofchecker/spoofchecker_class.c + spoofchecker_create.c +
//   spoofchecker_main.c (C, ICU uspoof_*/uset_* C API).

use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;
use crate::ext_intl_stage4_common::*;
use crate::ext_intl_stage5_common::*;
use crate::ext_intl_stage6_arginfo::*;
use crate::ext_intl_stage6_common::*;
use crate::ext_intl_stage5_handlers::{zend_object_iterator_funcs_layout, zend_object_iterator_layout};
use crate::ext_intl_stage6_consts::SPOOF_CONSTS;

unsafe extern "C" {
}

// ================= ResourceBundle =================
// ResourceBundle_object { intl_error error; UResourceBundle *me;
// UResourceBundle *child; zend_object zend; } zo@32, size 88.
#[repr(C)]
struct resourcebundle_layout {
    err: intl_error_layout,
    me: *mut UResourceBundle,
    child: *mut UResourceBundle,
    zo: [u8; 56],
}
const RB_ZO_OFFSET: usize = 32;
const RB_OBJECT_SIZE: usize = 88;

pub static ResourceBundle_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());
static RB_HANDLERS: php_zend_helpers::SyncCell<zend_object_handlers> = php_zend_helpers::SyncCell::new(handlers_box());

fn rb_from_zo(zo: &mut ::core::ffi::c_void) -> *mut resourcebundle_layout {
    ((zo as *mut ::core::ffi::c_void) as *mut u8).wrapping_sub(RB_ZO_OFFSET) as *mut resourcebundle_layout
}
fn rb_fetch(object: *mut zval) -> *mut resourcebundle_layout {
    unsafe {
    rb_from_zo(&mut *(obj_of_zval(object)))
    }
}
fn rb_err(rb: &mut resourcebundle_layout) -> *mut intl_error_layout {
    &raw mut (*rb).err
}

fn rb_free_obj(object: *mut ::core::ffi::c_void) {
    unsafe {
    let rb = rb_from_zo(&mut *(object));
    intl_error_reset(rb_err(&mut *(rb)) as *mut intl_error);
    if php_zend_type_core::ptr_is_present((*rb).me.is_null()) {
        ures_close((*rb).me);
    }
    if php_zend_type_core::ptr_is_present((*rb).child.is_null()) {
        ures_close((*rb).child);
    }
    zend_object_std_dtor(object);
    }
}
fn rb_create_object(
    ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let obj = alloc_object(RB_OBJECT_SIZE, RB_ZO_OFFSET, ce);
    let rb = obj as *mut resourcebundle_layout;
    intl_error_init(rb_err(&mut *(rb)));
    (*rb).me = ::core::ptr::null_mut();
    (*rb).child = ::core::ptr::null_mut();
    let zo = obj.add(RB_ZO_OFFSET);
    set_handlers(zo, (RB_HANDLERS.as_ptr() as *const _));
    zo as *mut ::core::ffi::c_void
    }
}

/// resourcebundle_extract_value
fn rb_extract_value(return_value: *mut zval, source: *mut resourcebundle_layout) {
    unsafe {
    // UResType: STRING 0, BINARY 1, TABLE 2, INT 7, ARRAY 8,
    // INT_VECTOR 14
    match ures_getType((*source).child) {
        0 => {
            let mut ilen: i32 = 0;
            let ufield = ures_getString(
                (*source).child,
                &raw mut ilen,
                &raw mut (*source).err.code,
            );
            if rb_check_status(source, b"Failed to retrieve string value\0", return_value) {
                return;
            }
            // INTL_METHOD_RETVAL_UTF8(source, ufield, ilen, 0)
            let u8str = intl_convert_utf16_to_utf8(
                ufield as *mut u16,
                ilen,
                &raw mut (*source).err.code,
            );
            if rb_check_status(source, b"Error converting value to UTF-8\0", return_value) {
                return;
            }
            retval_str(return_value, u8str);
        }
        1 => {
            let mut ilen: i32 = 0;
            let bfield = ures_getBinary(
                (*source).child,
                &raw mut ilen,
                &raw mut (*source).err.code,
            );
            if rb_check_status(source, b"Failed to retrieve binary value\0", return_value) {
                return;
            }
            retval_stringl(
                return_value,
                bfield as *const ::core::ffi::c_char,
                ilen as usize,
            );
        }
        7 => {
            let lfield = ures_getInt((*source).child, &raw mut (*source).err.code);
            if rb_check_status(source, b"Failed to retrieve integer value\0", return_value) {
                return;
            }
            retval_long(&mut *(return_value), lfield as i64);
        }
        14 => {
            let mut ilen: i32 = 0;
            let vfield = ures_getIntVector(
                (*source).child,
                &raw mut ilen,
                &raw mut (*source).err.code,
            );
            if rb_check_status(source, b"Failed to retrieve vector value\0", return_value) {
                return;
            }
            array_init(return_value);
            zend_hash_real_init_packed((*return_value).value.arr);
            for i in 0..ilen {
                add_next_index_long(return_value, *vfield.add(i as usize) as i64);
            }
        }
        8 | 2 => {
            object_init_ex(return_value, ResourceBundle_ce_ptr.get());
            let newrb = rb_fetch(return_value);
            (*newrb).me = (*source).child;
            (*source).child = ::core::ptr::null_mut();
            intl_errors_reset(rb_err(&mut *(source)));
        }
        _ => {}
    }
    }
}

/// INTL_METHOD_CHECK_STATUS for the RB layout: true = failed
/// (RETURN_FALSE set). Note extract_value's caller may have
/// return_value already holding a value only in the table case,
/// which does not check.
fn rb_check_status(
    rb: *mut resourcebundle_layout,
    msg: &[u8],
    return_value: *mut zval,
) -> bool {
    unsafe {
    intl_error_set_code(::core::ptr::null_mut(), (*rb).err.code);
    if php_zend_type_core::value_is_positive((*rb).err.code) {
        intl_errors_set_custom_msg(rb_err(&mut *(rb)), msg.as_ptr() as *const ::core::ffi::c_char);
        retval_bool(&mut *(return_value), false);
        return true;
    }
    false
    }
}

/// resourcebundle_ctor: object is return_value (this or fresh).
/// Returns false on FAILURE.
fn rb_ctor(
    execute_data: *mut zend_execute_data,
    object: *mut zval,
) -> bool {
    unsafe {
    let mut bundlename: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut bundlename_len: usize = 0;
    let mut locale: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut locale_len: usize = 0;
    let mut fallback: bool = true;
    let rb = rb_fetch(object);
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"s!s!|b\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut locale,
        &raw mut locale_len,
        &raw mut bundlename,
        &raw mut bundlename_len,
        &raw mut fallback,
    ) == FAILURE
    {
        return false;
    }
    if php_zend_type_core::ptr_is_present((*rb).me.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"ResourceBundle object is already constructed\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return false;
    }
    if !check_locale_len(locale_len) {
        return false;
    }
    if php_zend_type_core::ptr_is_absent(locale.is_null()) {
        locale = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    if bundlename_len >= MAXPATHLEN {
        zend_argument_value_error(
            2,
            b"is too long\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return false;
    }
    if fallback {
        (*rb).me = ures_open(bundlename, locale, &raw mut (*rb).err.code);
    } else {
        (*rb).me = ures_openDirect(bundlename, locale, &raw mut (*rb).err.code);
    }
    // INTL_CTOR_CHECK_STATUS(rb, "Cannot load libICU resource bundle")
    intl_error_set_code(::core::ptr::null_mut(), (*rb).err.code);
    if php_zend_type_core::value_is_positive((*rb).err.code) {
        intl_errors_set_custom_msg(
            rb_err(&mut *(rb)),
            b"Cannot load libICU resource bundle\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return false;
    }
    if !fallback
        && ((*rb).err.code == U_USING_FALLBACK_WARNING
            || (*rb).err.code == U_USING_DEFAULT_WARNING)
    {
        let mut pbuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        intl_errors_set_code(::core::ptr::null_mut(), (*rb).err.code);
        spprintf(
            &raw mut pbuf,
            0,
            b"Cannot load libICU resource '%s' without fallback from %s to %s\0".as_ptr()
                as *const ::core::ffi::c_char,
            if php_zend_type_core::ptr_is_absent(bundlename.is_null()) {
                b"(default data)\0".as_ptr() as *const ::core::ffi::c_char
            } else {
                bundlename
            },
            locale,
            ures_getLocaleByType((*rb).me, 0, &raw mut (*rb).err.code),
        );
        intl_errors_set_custom_msg(rb_err(&mut *(rb)), pbuf);
        _efree(pbuf as *mut ::core::ffi::c_void);
        return false;
    }
    true
    }
}

pub fn zim_ResourceBundle___construct(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    let old = ctor_exceptions_on();
    let this = this_ptr(execute_data);
    rb_ctor(execute_data, this);
    ctor_exceptions_restore(old);
    }

pub fn zif_resourcebundle_create(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    object_init_ex(return_value, ResourceBundle_ce_ptr.get());
    if !rb_ctor(execute_data, return_value) {
        zval_ptr_dtor(return_value);
        retval_null(&mut *(return_value));
    }
    }
}

/// resource_bundle_array_fetch: null return = throw.
fn rb_array_fetch(
    object: *mut ::core::ffi::c_void,
    offset_str: *mut zend_string,
    offset_int: i64,
    return_value: *mut zval,
    fallback: bool,
    offset_arg_num: u32,
) -> *mut zval {
    unsafe {
    let rb = rb_from_zo(&mut *(object));
    intl_error_reset(::core::ptr::null_mut());
    intl_error_reset(rb_err(&mut *(rb)) as *mut intl_error);
    let mut index: i32 = 0;
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let is_numeric = php_zend_type_core::ptr_is_absent(offset_str.is_null());
    if php_zend_type_core::ptr_is_present(offset_str.is_null()) {
        if zstr_len(offset_str) == 0 {
            if php_zend_type_core::value_is_nonzero(offset_arg_num) {
                zend_argument_must_not_be_empty_error(offset_arg_num);
            } else {
                zend_value_error(
                    b"Offset must not be empty\0".as_ptr() as *const ::core::ffi::c_char,
                );
            }
            return ::core::ptr::null_mut();
        }
        key = zstr_val(offset_str);
        (*rb).child = ures_getByKey((*rb).me, key, (*rb).child, &raw mut (*rb).err.code);
    } else {
        if !crate::intl_core::int32_arg_valid(offset_int) {
            if php_zend_type_core::value_is_nonzero(offset_arg_num) {
                zend_argument_value_error(
                    offset_arg_num,
                    b"index must be between %d and %d\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    i32::MIN,
                    i32::MAX,
                );
            } else {
                zend_value_error(
                    b"Index must be between %d and %d\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    i32::MIN,
                    i32::MAX,
                );
            }
            return ::core::ptr::null_mut();
        }
        index = offset_int as i32;
        (*rb).child =
            ures_getByIndex((*rb).me, index, (*rb).child, &raw mut (*rb).err.code);
    }
    intl_error_set_code(::core::ptr::null_mut(), (*rb).err.code);
    if php_zend_type_core::value_is_positive((*rb).err.code) {
        let mut pbuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        if is_numeric {
            spprintf(
                &raw mut pbuf,
                0,
                b"Cannot load resource element %d\0".as_ptr() as *const ::core::ffi::c_char,
                index,
            );
        } else {
            spprintf(
                &raw mut pbuf,
                0,
                b"Cannot load resource element '%s'\0".as_ptr()
                    as *const ::core::ffi::c_char,
                key,
            );
        }
        intl_errors_set_custom_msg(rb_err(&mut *(rb)), pbuf);
        _efree(pbuf as *mut ::core::ffi::c_void);
        retval_null(&mut *(return_value));
        return return_value;
    }
    if !fallback
        && ((*rb).err.code == U_USING_FALLBACK_WARNING
            || (*rb).err.code == U_USING_DEFAULT_WARNING)
    {
        let mut icuerror: UErrorCode = U_ZERO_ERROR;
        let locale = ures_getLocaleByType((*rb).me, 0, &raw mut icuerror);
        let mut pbuf: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        if is_numeric {
            spprintf(
                &raw mut pbuf,
                0,
                b"Cannot load element %d without fallback from to %s\0".as_ptr()
                    as *const ::core::ffi::c_char,
                index,
                locale,
            );
        } else {
            spprintf(
                &raw mut pbuf,
                0,
                b"Cannot load element '%s' without fallback from to %s\0".as_ptr()
                    as *const ::core::ffi::c_char,
                key,
                locale,
            );
        }
        intl_errors_set_custom_msg(rb_err(&mut *(rb)), pbuf);
        _efree(pbuf as *mut ::core::ffi::c_void);
        retval_null(&mut *(return_value));
        return return_value;
    }
    rb_extract_value(return_value, rb);
    return_value
    }
}

/// resourcebundle_array_get (read_dimension)
extern "C" fn rb_read_dimension(
    object: *mut ::core::ffi::c_void,
    offset: *mut zval,
    type_: i32,
    rv: *mut zval,
) -> *mut zval {
    unsafe {
    if php_zend_type_core::ptr_is_absent(offset.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Cannot apply [] to ResourceBundle object\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut();
    }
    let offset = zval_deref(offset);
    match (*offset).u1 & 0xff {
        IS_LONG => rb_array_fetch(object, ::core::ptr::null_mut(), (*offset).value.lval, rv, true, 0),
        IS_STRING => rb_array_fetch(object, (*offset).value.str_0, 0, rv, true, 0),
        _ => {
            let ce = ce_of_object(object);
            let ce_name = *((ce as *const u8).add(8) as *const *mut zend_string);
            zend_illegal_container_offset(ce_name, offset, type_);
            ::core::ptr::null_mut()
        }
    }
    }
}

/// resourcebundle_array_count (count_elements)
extern "C" fn rb_count_elements(
    object: *mut ::core::ffi::c_void,
    count: *mut i64,
) -> i32 {
    unsafe {
    let rb = rb_from_zo(&mut *(object));
    if php_zend_type_core::ptr_is_absent((*rb).me.is_null()) {
        intl_errors_set(
            rb_err(&mut *(rb)),
            U_ILLEGAL_ARGUMENT_ERROR,
            b"Found unconstructed ResourceBundle\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    *count = ures_getSize((*rb).me) as i64;
    SUCCESS
    }
}

pub fn zif_resourcebundle_get(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    {
    let mut fallback: bool = true;
    let mut resource_bundle: *mut zval = ::core::ptr::null_mut();
    let mut index_z: *mut zval = ::core::ptr::null_mut();
    if php_zend_helpers::c_zend_parse_parameters4(
        num_args(execute_data),
        b"Oz|b\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut resource_bundle,
        ResourceBundle_ce_ptr.get(),
        &raw mut index_z,
        &raw mut fallback,
    ) == FAILURE
    {
        return;
    }
    let Some((offset_str, offset_long)) = parse_str_or_long(index_z, 2) else {
        return;
    };
    let retval = rb_array_fetch(
        obj_of_zval(resource_bundle),
        offset_str,
        offset_long,
        return_value,
        fallback,
        2,
    );
    if php_zend_type_core::ptr_is_absent(retval.is_null()) {
        return;
    }
    }
}

pub fn zim_ResourceBundle_get(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    {
    let mut fallback: bool = true;
    let mut index_z: *mut zval = ::core::ptr::null_mut();
    if php_zend_helpers::c_zend_parse_parameters2(
        num_args(execute_data),
        b"z|b\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut index_z,
        &raw mut fallback,
    ) == FAILURE
    {
        return;
    }
    let Some((offset_str, offset_long)) = parse_str_or_long(index_z, 1) else {
        return;
    };
    let this = this_ptr(execute_data);
    rb_array_fetch(
        obj_of_zval(this),
        offset_str,
        offset_long,
        return_value,
        fallback,
        1,
    );
    }
}

/// RESOURCEBUNDLE_METHOD_FETCH_OBJECT for zif_ functions reused
/// as methods: zend_parse_method_parameters "O" + unconstructed
/// check. Returns null rb when thrown / parse failed.
fn rb_method_fetch(
    execute_data: *mut zend_execute_data,
    check_constructed: bool,
) -> *mut resourcebundle_layout {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"O\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        ResourceBundle_ce_ptr.get(),
    ) == FAILURE
    {
        return ::core::ptr::null_mut();
    }
    let rb = rb_fetch(object);
    if check_constructed {
        intl_error_reset(rb_err(&mut *(rb)) as *mut intl_error);
        if php_zend_type_core::ptr_is_absent((*rb).me.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut(),
                b"Found unconstructed ResourceBundle\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null_mut();
        }
    }
    rb
    }
}

pub fn zif_resourcebundle_count(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let rb = rb_method_fetch(execute_data, true);
    if php_zend_type_core::ptr_is_absent(rb.is_null()) {
        return;
    }
    retval_long(&mut *(return_value), ures_getSize((*rb).me) as i64);
    }
}
#[no_mangle]

pub fn zif_resourcebundle_locales(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut bundlename: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut bundlename_len: usize = 0;
    let mut icuerror: UErrorCode = U_ZERO_ERROR;
    intl_errors_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"s\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut bundlename,
        &raw mut bundlename_len,
    ) == FAILURE
    {
        return;
    }
    if bundlename_len >= MAXPATHLEN {
        zend_argument_value_error(
            1,
            b"is too long\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero(bundlename_len) {
        bundlename = ::core::ptr::null_mut();
    }
    let icuenum = ures_openAvailableLocales(bundlename, &raw mut icuerror);
    // INTL_CHECK_STATUS(icuerror, "Cannot fetch locales list")
    intl_error_set_code(::core::ptr::null_mut(), icuerror);
    if php_zend_type_core::value_is_positive(icuerror) {
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Cannot fetch locales list\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    uenum_reset(icuenum, &raw mut icuerror);
    intl_error_set_code(::core::ptr::null_mut(), icuerror);
    if php_zend_type_core::value_is_positive(icuerror) {
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Cannot iterate locales list\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    array_init(return_value);
    loop {
        let mut entry_len: i32 = 0;
        let entry = uenum_next(icuenum, &raw mut entry_len, &raw mut icuerror);
        if php_zend_type_core::ptr_is_absent(entry.is_null()) {
            break;
        }
        add_next_index_stringl(return_value, entry, entry_len as usize);
    }
    uenum_close(icuenum);
    }
}

pub fn zif_resourcebundle_get_error_code(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let rb = rb_method_fetch(execute_data, false);
    if php_zend_type_core::ptr_is_absent(rb.is_null()) {
        return;
    }
    retval_long(&mut *(return_value), (*rb).err.code as i64);
    }
}
#[no_mangle]

pub fn zif_resourcebundle_get_error_message(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let rb = rb_method_fetch(execute_data, false);
    if php_zend_type_core::ptr_is_absent(rb.is_null()) {
        return;
    }
    let message = intl_error_get_message(rb_err(&mut *(rb)));
    retval_str(return_value, message);
    }
}

pub fn zim_ResourceBundle_getIterator(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    {
    if php_zend_helpers::c_zend_parse_parameters0(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    zend_create_internal_iterator_zval(return_value, this_ptr(execute_data));
    }
}

// ---- ResourceBundle iterator ----
// ResourceBundle_iterator { zend_object_iterator intern;
// ResourceBundle_object *subject; bool is_table;
// zend_long length; zval current; char *currentkey;
// zend_long i; }
#[repr(C)]
struct rb_iterator_layout {
    intern: zend_object_iterator_layout,
    subject: *mut resourcebundle_layout,
    is_table: bool,
    _pad: [u8; 7],
    length: i64,
    current: zval,
    currentkey: *mut ::core::ffi::c_char,
    i: i64,
}

fn rb_iterator_read(iterator: *mut rb_iterator_layout) {
    unsafe {
    let mut icuerror: UErrorCode = U_ZERO_ERROR;
    let rb = (*iterator).subject;
    (*rb).child = ures_getByIndex(
        (*rb).me,
        (*iterator).i as i32,
        (*rb).child,
        &raw mut icuerror,
    );
    if php_zend_type_core::value_is_nonpositive(icuerror) {
        if (*iterator).is_table {
            (*iterator).currentkey = _estrdup(ures_getKey((*rb).child));
        }
        rb_extract_value(&raw mut (*iterator).current, rb);
    } else {
        (*iterator).current.u1 = IS_UNDEF;
    }
    }
}
fn rb_iterator_invalidate(iter: *mut zend_object_iterator_layout) {
    unsafe {
    let iterator = iter as *mut rb_iterator_layout;
    if (*iterator).current.u1 & 0xff != IS_UNDEF {
        zval_ptr_dtor(&raw mut (*iterator).current);
        (*iterator).current.u1 = IS_UNDEF;
    }
    if php_zend_type_core::ptr_is_present((*iterator).currentkey.is_null()) {
        _efree((*iterator).currentkey as *mut ::core::ffi::c_void);
        (*iterator).currentkey = ::core::ptr::null_mut();
    }
    }
}
fn rb_iterator_dtor(iter: *mut zend_object_iterator_layout) {
    unsafe {
    let iterator = iter as *mut rb_iterator_layout;
    rb_iterator_invalidate(iter);
    zval_ptr_dtor(&raw mut (*iterator).intern.data);
    }
}
fn rb_iterator_has_more(iter: *mut zend_object_iterator_layout) -> i32 {
    let iterator = iter as *mut rb_iterator_layout;
    if php_zend_helpers::ptr_mut(iterator).i < php_zend_helpers::ptr_mut(iterator).length {
        SUCCESS
    } else {
        FAILURE
    }
    }
fn rb_iterator_current(
    iter: *mut zend_object_iterator_layout,
) -> *mut zval {
    unsafe {
    let iterator = iter as *mut rb_iterator_layout;
    if (*iterator).current.u1 & 0xff == IS_UNDEF {
        rb_iterator_read(iterator);
    }
    &raw mut (*iterator).current
    }
}
fn rb_iterator_key(iter: *mut zend_object_iterator_layout, key: *mut zval) {
    unsafe {
    let iterator = iter as *mut rb_iterator_layout;
    if (*iterator).current.u1 & 0xff == IS_UNDEF {
        rb_iterator_read(iterator);
    }
    if (*iterator).is_table {
        retval_stringl(
            key,
            (*iterator).currentkey,
            libc_strlen((*iterator).currentkey),
        );
    } else {
        retval_long(&mut *(key), (*iterator).i);
    }
    }
}
fn rb_iterator_step(iter: *mut zend_object_iterator_layout) {
    let iterator = iter as *mut rb_iterator_layout;
    php_zend_helpers::ptr_mut(iterator).i += 1;
    rb_iterator_invalidate(iter);
    }
fn rb_iterator_reset(iter: *mut zend_object_iterator_layout) {
    let iterator = iter as *mut rb_iterator_layout;
    php_zend_helpers::ptr_mut(iterator).i = 0;
    rb_iterator_invalidate(iter);
    }

static RB_ITERATOR_FUNCS: zend_object_iterator_funcs_layout =
    zend_object_iterator_funcs_layout {
        dtor: Some(rb_iterator_dtor),
        valid: Some(rb_iterator_has_more),
        get_current_data: Some(rb_iterator_current),
        get_current_key: Some(rb_iterator_key),
        move_forward: Some(rb_iterator_step),
        rewind: Some(rb_iterator_reset),
        invalidate_current: Some(rb_iterator_invalidate),
        get_gc: None,
    };

/// resourcebundle_get_iterator (ce->get_iterator)
extern "C" fn rb_get_iterator(
    _ce: *mut zend_class_entry,
    object: *mut zval,
    byref: i32,
) -> *mut ::core::ffi::c_void {
    unsafe {
    if php_zend_type_core::value_is_nonzero(byref) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"An iterator cannot be used with foreach by reference\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut();
    }
    let rb = rb_fetch(object);
    let iterator = _emalloc(::core::mem::size_of::<rb_iterator_layout>())
        as *mut rb_iterator_layout;
    ::core::ptr::write_bytes(
        iterator as *mut u8,
        0,
        ::core::mem::size_of::<rb_iterator_layout>(),
    );
    zend_iterator_init(iterator as *mut ::core::ffi::c_void);
    // Z_ADDREF_P(object); ZVAL_OBJ(&intern.data, Z_OBJ_P(object))
    zval_obj_copy(&raw mut (*iterator).intern.data, obj_of_zval(object));
    (*iterator).intern.funcs = &raw const RB_ITERATOR_FUNCS;
    (*iterator).subject = rb;
    (*iterator).is_table = ures_getType((*rb).me) == 2;
    (*iterator).length = ures_getSize((*rb).me) as i64;
    (*iterator).current.u1 = IS_UNDEF;
    (*iterator).currentkey = ::core::ptr::null_mut();
    (*iterator).i = 0;
    iterator as *mut ::core::ffi::c_void
    }
}

/// resourcebundle_register_class
pub fn resourcebundle_register_class() {
    unsafe {
    let ce = register_internal_class(
        b"ResourceBundle\0",
        &raw const CLASS_RESOURCEBUNDLE_METHODS as *const zend_function_entry,
        ZEND_ACC_NOT_SERIALIZABLE,
    );
    zend_class_implements(ce, 2, zend_ce_aggregate.get(), zend_ce_countable.get());
    ResourceBundle_ce_ptr.set(ce);
    (*ce).create_object = Some(rb_create_object);
    (*ce).default_object_handlers = (RB_HANDLERS.as_ptr() as *const _) as *const ::core::ffi::c_void;
    ce_set_get_iterator(ce, rb_get_iterator);
    init_handlers(
        RB_HANDLERS.as_ptr(),
        RB_ZO_OFFSET as i32,
        Some(rb_free_obj),
        None,
        None, // clone_obj NULL: ICU ResourceBundle has no clone
    );
    handler_set_read_dimension(&mut *RB_HANDLERS.as_ptr(), rb_read_dimension);
    handler_set_count_elements(&mut *RB_HANDLERS.as_ptr(), rb_count_elements);
    }
}

// ================= IntlDatePatternGenerator =================
// IntlDatePatternGenerator_object { intl_error err;
// DateTimePatternGenerator *dtpg; zend_object zo; } zo@24.
pub static IntlDatePatternGenerator_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());
static DTPG_HANDLERS: php_zend_helpers::SyncCell<zend_object_handlers> = php_zend_helpers::SyncCell::new(handlers_box());

fn dtpg_fetch(object: *mut zval) -> *mut intl_object_layout {
    fetch_intl_object(object)
    }
fn dtpg_free_obj(object: *mut ::core::ffi::c_void) {
    unsafe {
    let co = (object as *mut u8).sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
    if php_zend_type_core::ptr_is_present((*co).handle.is_null()) {
        udatpg_close((*co).handle as *mut UDateTimePatternGenerator);
        (*co).handle = ::core::ptr::null_mut();
    }
    intl_error_reset(err_ptr(&mut *(co)) as *mut intl_error);
    zend_object_std_dtor(object);
    }
}
fn dtpg_create_object(
    ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let obj = alloc_object(INTL_OBJECT_SIZE, INTL_OBJECT_ZO_OFFSET, ce);
    let co = obj as *mut intl_object_layout;
    intl_error_init(err_ptr(&mut *(co)));
    (*co).handle = ::core::ptr::null_mut();
    let zo = obj.add(INTL_OBJECT_ZO_OFFSET);
    set_handlers(zo, (DTPG_HANDLERS.as_ptr() as *const _));
    zo as *mut ::core::ffi::c_void
    }
}
fn dtpg_clone_obj(
    object: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let orig = (object as *mut u8).sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
    let ret_val = dtpg_create_object(ce_of_object(object));
    let new = (ret_val as *mut u8).sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
    zend_objects_clone_members(ret_val, object);
    if php_zend_type_core::ptr_is_present((*orig).handle.is_null()) {
        let mut status: UErrorCode = U_ZERO_ERROR;
        let cloned = udatpg_clone(
            (*orig).handle as *const UDateTimePatternGenerator,
            &raw mut status,
        );
        if php_zend_type_core::ptr_is_absent(cloned.is_null()) {
            zend_throw_error(
                ::core::ptr::null_mut(),
                b"Failed to clone IntlDatePatternGenerator\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
        } else {
            (*new).handle = cloned as *mut ::core::ffi::c_void;
        }
    } else {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Cannot clone uninitialized IntlDatePatternGenerator\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
    }
    ret_val
    }
}

/// dtpg_ctor: object is return_value. False on FAILURE.
fn dtpg_ctor(execute_data: *mut zend_execute_data, object: *mut zval) -> bool {
    unsafe {
    let mut locale_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut locale_len: usize = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"|s!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut locale_str,
        &raw mut locale_len,
    ) == FAILURE
    {
        return false;
    }
    let dtpgo = dtpg_fetch(object);
    intl_error_reset(err_ptr(&mut *(dtpgo)) as *mut intl_error);
    if php_zend_type_core::ptr_is_present((*dtpgo).handle.is_null()) {
        intl_errors_set(
            err_ptr(&mut *(dtpgo)),
            U_ILLEGAL_ARGUMENT_ERROR,
            b"Cannot call constructor twice\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return false;
    }
    if !check_locale_len(locale_len) {
        return false;
    }
    if php_zend_type_core::value_is_zero(locale_len) {
        locale_str = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    if locale_is_bogus(bytes_of(locale_str, libc_strlen(locale_str)).as_slice()) {
        intl_errors_set(
            err_ptr(&mut *(dtpgo)),
            U_ILLEGAL_ARGUMENT_ERROR,
            b"Invalid locale\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return false;
    }
    (*dtpgo).handle =
        udatpg_open(locale_str, err_code_ptr(&mut *(dtpgo))) as *mut ::core::ffi::c_void;
    if err_code(dtpgo) > 0 {
        intl_error_set(
            ::core::ptr::null_mut(),
            err_code(dtpgo),
            b"Error creating DateTimePatternGenerator\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return false;
    }
    true
    }
}

pub fn zim_IntlDatePatternGenerator_create(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    object_init_ex(return_value, IntlDatePatternGenerator_ce_ptr.get());
    if !dtpg_ctor(execute_data, return_value) {
        zval_ptr_dtor(return_value);
        retval_null(&mut *(return_value));
    }
    }
}
pub fn zim_IntlDatePatternGenerator___construct(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    let old = ctor_exceptions_on();
    dtpg_ctor(execute_data, this_ptr(execute_data));
    ctor_exceptions_restore(old);
    }
pub fn zim_IntlDatePatternGenerator_getBestPattern(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut skeleton_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut skeleton_len: usize = 0;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Os\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        IntlDatePatternGenerator_ce_ptr.get(),
        &raw mut skeleton_str,
        &raw mut skeleton_len,
    ) == FAILURE
    {
        return;
    }
    let dtpgo = fetch_constructed(
        object,
        b"Found unconstructed IntlDatePatternGenerator\0",
    );
    if php_zend_type_core::ptr_is_absent(dtpgo.is_null()) {
        return;
    }
    // intl_stringFromChar(skeleton_uncleaned, ...)
    let skeleton_bytes = bytes_of(skeleton_str, skeleton_len);
    let Some(uncleaned) = utf8_to_utf16_status(&skeleton_bytes, err_code_ptr(&mut *(dtpgo)))
    else {
        if check_status(dtpgo, b"Skeleton is not a valid UTF-8 string\0", return_value) {
            return;
        }
        return;
    };
    let dtpg = (*dtpgo).handle as *mut UDateTimePatternGenerator;
    // getSkeleton(skeleton_uncleaned)
    let skeleton = icu_utf16_call(
        |buf, cap, status| {
            udatpg_getSkeleton(
                dtpg,
                uncleaned.as_ptr(),
                uncleaned.len() as i32,
                buf,
                cap,
                status,
            )
        },
        err_code_ptr(&mut *(dtpgo)),
    );
    if check_status(dtpgo, b"Error getting cleaned skeleton\0", return_value) {
        return;
    }
    let skeleton = skeleton;
    // getBestPattern(skeleton)
    let result = icu_utf16_call(
        |buf, cap, status| {
            udatpg_getBestPattern(
                dtpg,
                skeleton.as_ptr(),
                skeleton.len() as i32,
                buf,
                cap,
                status,
            )
        },
        err_code_ptr(&mut *(dtpgo)),
    );
    if check_status(dtpgo, b"Error retrieving pattern\0", return_value) {
        return;
    }
    let result = result;
    // intl_charFromString(result)
    let u8str = intl_convert_utf16_to_utf8(
        result.as_ptr() as *mut u16,
        result.len() as i32,
        err_code_ptr(&mut *(dtpgo)),
    );
    if check_status(dtpgo, b"Error converting result to UTF-8\0", return_value) {
        return;
    }
    retval_str(return_value, u8str);
    }
}

/// dateformat_register_IntlDatePatternGenerator_class
pub fn dateformat_register_IntlDatePatternGenerator_class() {
    let ce = register_internal_class(
        b"IntlDatePatternGenerator\0",
        &raw const CLASS_INTLDATEPATTERNGENERATOR_METHODS as *const zend_function_entry,
        ZEND_ACC_NOT_SERIALIZABLE,
    );
    IntlDatePatternGenerator_ce_ptr.set(ce);
    php_zend_helpers::ptr_mut(ce).create_object = Some(dtpg_create_object);
    php_zend_helpers::ptr_mut(ce).default_object_handlers = (DTPG_HANDLERS.as_ptr() as *const _) as *const ::core::ffi::c_void;
    init_handlers(
        DTPG_HANDLERS.as_ptr(),
        INTL_OBJECT_ZO_OFFSET as i32,
        Some(dtpg_free_obj),
        None,
        Some(dtpg_clone_obj),
    );
    }

// ================= Spoofchecker =================
// Spoofchecker_object { intl_error err; USpoofChecker *uspoof;
// USpoofCheckResult *uspoofres; zend_object zo; } zo@32, 88.
#[repr(C)]
struct spoof_layout {
    err: intl_error_layout,
    uspoof: *mut USpoofChecker,
    uspoofres: *mut USpoofCheckResult,
    zo: [u8; 56],
}
const SPOOF_ZO_OFFSET: usize = 32;
const SPOOF_OBJECT_SIZE: usize = 88;

pub static Spoofchecker_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());
static SPOOF_HANDLERS: php_zend_helpers::SyncCell<zend_object_handlers> = php_zend_helpers::SyncCell::new(handlers_box());

fn spoof_from_zo(zo: &mut ::core::ffi::c_void) -> *mut spoof_layout {
    ((zo as *mut ::core::ffi::c_void) as *mut u8).wrapping_sub(SPOOF_ZO_OFFSET) as *mut spoof_layout
}
fn spoof_err(co: &mut spoof_layout) -> *mut intl_error_layout {
    &raw mut (*co).err
}
/// SPOOFCHECKER_METHOD_FETCH_OBJECT
fn spoof_fetch_constructed(
    execute_data: *mut zend_execute_data,
) -> *mut spoof_layout {
    unsafe {
    let co = spoof_from_zo(&mut *(obj_of_zval(this_ptr(execute_data))));
    intl_error_reset(spoof_err(&mut *(co)) as *mut intl_error);
    if php_zend_type_core::ptr_is_absent((*co).uspoof.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Found unconstructed Spoofchecker\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut();
    }
    co
    }
}
fn spoof_destroy(co: *mut spoof_layout) {
    unsafe {
    if php_zend_type_core::ptr_is_present((*co).uspoof.is_null()) {
        uspoof_close((*co).uspoof);
        (*co).uspoof = ::core::ptr::null_mut();
    }
    if php_zend_type_core::ptr_is_present((*co).uspoofres.is_null()) {
        uspoof_closeCheckResult((*co).uspoofres);
        (*co).uspoofres = ::core::ptr::null_mut();
    }
    intl_error_reset(spoof_err(&mut *(co)) as *mut intl_error);
    }
}
fn spoof_free_obj(object: *mut ::core::ffi::c_void) {
    unsafe {
    let co = spoof_from_zo(&mut *(object));
    zend_object_std_dtor(object);
    spoof_destroy(co);
    }
}
fn spoof_create_object(
    ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let obj = alloc_object(SPOOF_OBJECT_SIZE, SPOOF_ZO_OFFSET, ce);
    let co = obj as *mut spoof_layout;
    intl_error_init(spoof_err(&mut *(co)));
    (*co).uspoof = ::core::ptr::null_mut();
    (*co).uspoofres = ::core::ptr::null_mut();
    let zo = obj.add(SPOOF_ZO_OFFSET);
    set_handlers(zo, (SPOOF_HANDLERS.as_ptr() as *const _));
    zo as *mut ::core::ffi::c_void
    }
}
fn spoof_clone_obj(
    object: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let orig = spoof_from_zo(&mut *(object));
    let new_obj = spoof_create_object(ce_of_object(object));
    let new = spoof_from_zo(&mut *(new_obj));
    zend_objects_clone_members(new_obj, object);
    if php_zend_type_core::ptr_is_present((*orig).uspoof.is_null()) {
        let mut error: UErrorCode = U_ZERO_ERROR;
        (*new).uspoof = uspoof_clone((*orig).uspoof, &raw mut error);
        if php_zend_type_core::value_is_positive(error) {
            spoof_free_obj(new_obj);
            zend_throw_error(
                ::core::ptr::null_mut(),
                b"Failed to clone SpoofChecker\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
    } else {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Cannot clone uninitialized SpoofChecker\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
    }
    new_obj
    }
}

/// spoofchecker_register_Spoofchecker_class
pub fn spoofchecker_register_Spoofchecker_class() {
    let ce = register_internal_class(
        b"Spoofchecker\0",
        &raw const CLASS_SPOOFCHECKER_METHODS as *const zend_function_entry,
        ZEND_ACC_NOT_SERIALIZABLE,
    );
    Spoofchecker_ce_ptr.set(ce);
    for (name, value) in SPOOF_CONSTS {
        declare_long_const(ce, name, php_zend_helpers::ptr_read(value));
    }
    php_zend_helpers::ptr_mut(ce).create_object = Some(spoof_create_object);
    php_zend_helpers::ptr_mut(ce).default_object_handlers = (SPOOF_HANDLERS.as_ptr() as *const _) as *const ::core::ffi::c_void;
    init_handlers(
        SPOOF_HANDLERS.as_ptr(),
        SPOOF_ZO_OFFSET as i32,
        Some(spoof_free_obj),
        None,
        Some(spoof_clone_obj),
    );
    }

pub fn zim_Spoofchecker___construct(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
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
    let co = spoof_from_zo(&mut *(obj_of_zval(this_ptr(execute_data))));
    intl_error_reset(spoof_err(&mut *(co)) as *mut intl_error);
    if php_zend_type_core::ptr_is_present((*co).uspoof.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Spoofchecker object is already constructed\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return;
    }
    (*co).uspoof = uspoof_open(&raw mut (*co).err.code);
    if php_zend_type_core::value_is_positive((*co).err.code) {
        zend_throw_exception(
            IntlException_ce_ptr.get() as *mut _,
            b"Spoofchecker::__construct(): unable to open ICU Spoof Checker\0".as_ptr()
                as *const ::core::ffi::c_char,
            0,
        );
    }
    // USPOOF_HIGHLY_RESTRICTIVE
    uspoof_setRestrictionLevel((*co).uspoof, 0x30000000);
    (*co).uspoofres = uspoof_openCheckResult(&raw mut (*co).err.code);
    }
}

fn spoof_warn(co: *mut spoof_layout) {
    unsafe {
    php_error_docref(
        ::core::ptr::null_mut(),
        2, // E_WARNING
        b"(%d) %s\0".as_ptr() as *const ::core::ffi::c_char,
        (*co).err.code,
        u_errorName((*co).err.code),
    );
    }
}

pub fn zim_Spoofchecker_isSuspicious(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut text: *mut zend_string = ::core::ptr::null_mut();
    let mut error_code: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"S|z\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut text,
        &raw mut error_code,
    ) == FAILURE
    {
        return;
    }
    let co = spoof_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    let ret = uspoof_check2UTF8(
        (*co).uspoof,
        zstr_val(text),
        zstr_len(text) as i32,
        (*co).uspoofres,
        &raw mut (*co).err.code,
    );
    if php_zend_type_core::value_is_positive((*co).err.code) {
        spoof_warn(co);
        let errmask =
            uspoof_getCheckResultChecks((*co).uspoofres, &raw mut (*co).err.code);
        if errmask != ret {
            php_error_docref(
                ::core::ptr::null_mut(),
                2,
                b"unexpected error (%d), does not relate to the flags passed to setChecks (%d)\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                ret,
                errmask,
            );
        }
        retval_bool(&mut *(return_value), true);
        return;
    }
    if php_zend_type_core::ptr_is_present(error_code.is_null()) {
        try_assign_ref_long(error_code, ret as i64);
    }
    retval_bool(&mut *(return_value), php_zend_type_core::value_is_nonzero(ret));
    }
}

pub fn zim_Spoofchecker_areConfusable(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut s1: *mut zend_string = ::core::ptr::null_mut();
    let mut s2: *mut zend_string = ::core::ptr::null_mut();
    let mut error_code: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"SS|z\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut s1,
        &raw mut s2,
        &raw mut error_code,
    ) == FAILURE
    {
        return;
    }
    let co = spoof_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    let mut ret: i32 = 0;
    if zstr_len(s1) > i32::MAX as usize || zstr_len(s2) > i32::MAX as usize {
        (*co).err.code = U_BUFFER_OVERFLOW_ERROR;
    } else {
        ret = uspoof_areConfusableUTF8(
            (*co).uspoof,
            zstr_val(s1),
            zstr_len(s1) as i32,
            zstr_val(s2),
            zstr_len(s2) as i32,
            &raw mut (*co).err.code,
        );
    }
    if php_zend_type_core::value_is_positive((*co).err.code) {
        spoof_warn(co);
        retval_bool(&mut *(return_value), true);
        return;
    }
    if php_zend_type_core::ptr_is_present(error_code.is_null()) {
        try_assign_ref_long(error_code, ret as i64);
    }
    retval_bool(&mut *(return_value), php_zend_type_core::value_is_nonzero(ret));
    }
}

pub fn zim_Spoofchecker_setAllowedLocales(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    unsafe {
    let mut locales: *mut zend_string = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"S\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut locales,
    ) == FAILURE
    {
        return;
    }
    let co = spoof_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    uspoof_setAllowedLocales((*co).uspoof, zstr_val(locales), &raw mut (*co).err.code);
    if php_zend_type_core::value_is_positive((*co).err.code) {
        spoof_warn(co);
    }
    }
}

pub fn zim_Spoofchecker_setChecks(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    unsafe {
    let mut checks: i64 = 0;
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut checks,
    ) == FAILURE
    {
        return;
    }
    let co = spoof_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    uspoof_setChecks((*co).uspoof, checks as i32, &raw mut (*co).err.code);
    if php_zend_type_core::value_is_positive((*co).err.code) {
        spoof_warn(co);
    }
    }
}

pub fn zim_Spoofchecker_setRestrictionLevel(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    unsafe {
    let mut level: i64 = 0;
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut level,
    ) == FAILURE
    {
        return;
    }
    let co = spoof_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    // USPOOF_ASCII / SINGLE_SCRIPT_RESTRICTIVE /
    // HIGHLY_RESTRICTIVE / MODERATELY_RESTRICTIVE /
    // MINIMALLY_RESTRICTIVE / UNRESTRICTIVE (oracle-measured
    // via SPOOF_CONSTS values below)
    let valid = [
        0x10000000i64, // ASCII
        0x20000000,    // SINGLE_SCRIPT_RESTRICTIVE
        0x30000000,    // HIGHLY_RESTRICTIVE
        0x40000000,    // MODERATELY_RESTRICTIVE
        0x50000000,    // MINIMALLY_RESTRICTIVE
        0x60000000,    // UNRESTRICTIVE
    ];
    if !valid.contains(&level) {
        zend_argument_value_error(
            1,
            b"must be one of Spoofchecker::ASCII, Spoofchecker::SINGLE_SCRIPT_RESTRICTIVE, Spoofchecker::HIGHLY_RESTRICTIVE, Spoofchecker::MODERATELY_RESTRICTIVE, Spoofchecker::MINIMALLY_RESTRICTIVE, or Spoofchecker::UNRESTRICTIVE\0"
                .as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    uspoof_setRestrictionLevel((*co).uspoof, level as i32);
    }
}

pub fn zim_Spoofchecker_setAllowedChars(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    unsafe {
    let mut pattern: *mut zend_string = ::core::ptr::null_mut();
    let mut pattern_option: i64 = 0;
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"S|l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut pattern,
        &raw mut pattern_option,
    ) == FAILURE
    {
        return;
    }
    let co = spoof_fetch_constructed(execute_data);
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    let pattern_len = zstr_len(pattern);
    if pattern_len > i32::MAX as usize {
        zend_argument_value_error(
            1,
            b"must be less than or equal to %d bytes long\0".as_ptr()
                as *const ::core::ffi::c_char,
            i32::MAX,
        );
        return;
    }
    let pattern_bytes = zstr_bytes(pattern);
    if pattern_bytes.first() != Some(&b'[') || pattern_bytes.last() != Some(&b']') {
        zend_argument_value_error(
            1,
            b"must be a valid regular expression character set pattern\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return;
    }
    // intl_convert_utf8_to_utf16(&upattern, ...)
    let mut upattern: *mut u16 = ::core::ptr::null_mut();
    let mut upattern_len: i32 = 0;
    intl_convert_utf8_to_utf16(
        &raw mut upattern,
        &raw mut upattern_len,
        zstr_val(pattern),
        pattern_len,
        &raw mut (*co).err.code,
    );
    if php_zend_type_core::value_is_positive((*co).err.code) {
        zend_argument_value_error(
            1,
            b"string conversion to unicode encoding failed (%d) %s\0".as_ptr()
                as *const ::core::ffi::c_char,
            (*co).err.code,
            u_errorName((*co).err.code),
        );
        if php_zend_type_core::ptr_is_present(upattern.is_null()) {
            _efree(upattern as *mut ::core::ffi::c_void);
        }
        return;
    }
    let set = uset_openEmpty();
    // USET_IGNORE_SPACE=1, CASE_INSENSITIVE=2, ADD_CASE_MAPPINGS=4,
    // SIMPLE_CASE_INSENSITIVE=6 (ICU 73+)
    if php_zend_type_core::value_is_nonzero(pattern_option)
        && php_zend_type_core::value_is_not_one(pattern_option)
        && pattern_option != (1 | 6)
        && pattern_option != (1 | 2)
        && pattern_option != (1 | 4)
    {
        zend_argument_value_error(
            2,
            b"must be a valid pattern option, 0 or (SpoofChecker::IGNORE_SPACE|(<none> or SpoofChecker::CASE_INSENSITIVE or SpoofChecker::ADD_CASE_MAPPINGS or SpoofChecker::SIMPLE_CASE_INSENSITIVE))\0"
                .as_ptr() as *const ::core::ffi::c_char,
        );
        uset_close(set);
        _efree(upattern as *mut ::core::ffi::c_void);
        return;
    }
    uset_applyPattern(
        set,
        upattern,
        upattern_len,
        pattern_option as u32,
        &raw mut (*co).err.code,
    );
    if php_zend_type_core::value_is_positive((*co).err.code) {
        zend_argument_value_error(
            1,
            b"must be a valid regular expression character set pattern (%d) %s\0".as_ptr()
                as *const ::core::ffi::c_char,
            (*co).err.code,
            u_errorName((*co).err.code),
        );
        uset_close(set);
        _efree(upattern as *mut ::core::ffi::c_void);
        return;
    }
    uset_compact(set);
    uspoof_setAllowedChars((*co).uspoof, set, &raw mut (*co).err.code);
    uset_close(set);
    _efree(upattern as *mut ::core::ffi::c_void);
    if php_zend_type_core::value_is_positive((*co).err.code) {
        spoof_warn(co);
    }
    }
}
