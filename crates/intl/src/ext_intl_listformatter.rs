use crate::ext_intl_intl_error::IntlException_ce_ptr;
// Round 521 stage 4: hand translation of
// ext/intl/listformatter/listformatter_class.c +
// listformatter_arginfo.h. Upstream is C binding ICU
// ulistfmt_*; translated to Rust, ICU 74 C API bound
// (ulistfmt_*_74), ext/intl C/C++ never compiled/linked
// as-is. ListFormatter_object layout is the stage-3
// intl_object_layout (err@0, ulistfmt@16, zo@24, 80 bytes).
// Final class, no dynamic properties, not serializable,
// uncloneable (clone_obj = NULL upstream).

use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;
use crate::ext_intl_stage4_common::*;

#[repr(C)]
pub struct UListFormatter {
    _private: [u8; 0],
}
unsafe extern "C" {
    #[link_name = "ulistfmt_openForType_74"]
    fn ulistfmt_openForType(
        locale: *const ::core::ffi::c_char,
        type_: i32,
        width: i32,
        status: *mut UErrorCode,
    ) -> *mut UListFormatter;
    #[link_name = "ulistfmt_close_74"]
    fn ulistfmt_close(fmt: *mut UListFormatter);
    #[link_name = "ulistfmt_format_74"]
    fn ulistfmt_format(
        fmt: *const UListFormatter,
        strings: *const *const u16,
        string_lengths: *const i32,
        string_count: i32,
        result: *mut u16,
        result_capacity: i32,
        status: *mut UErrorCode,
    ) -> i32;
}

pub static ListFormatter_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());
static LISTFORMATTER_HANDLERS: php_zend_helpers::SyncCell<zend_object_handlers> = php_zend_helpers::SyncCell::new(zend_object_handlers {
    offset: 0,
    _pad: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    rest: [::core::ptr::null_mut(); 22],
});

fn listformatter_free_obj(object: *mut ::core::ffi::c_void) {
    unsafe {
    let obj = (object as *mut u8).sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
    if php_zend_type_core::ptr_is_present((*obj).handle.is_null()) {
        ulistfmt_close((*obj).handle as *mut UListFormatter);
    }
    (*obj).handle = ::core::ptr::null_mut();
    intl_error_reset(err_ptr(&mut *(obj)) as *mut intl_error);
    zend_object_std_dtor(zo_ptr(obj));
    }
}
fn listformatter_create_object(
    ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let obj = zend_object_alloc(INTL_OBJECT_SIZE, ce);
    (*obj).handle = ::core::ptr::null_mut();
    intl_error_reset(err_ptr(&mut *(obj)) as *mut intl_error);
    zend_object_std_init(zo_ptr(obj), ce);
    object_properties_init(zo_ptr(obj), ce);
    // obj->zo.handlers = &listformatter_handlers (handlers@24)
    *((zo_ptr(obj) as *mut u8).add(24) as *mut *const zend_object_handlers) =
        (LISTFORMATTER_HANDLERS.as_ptr() as *const _);
    zo_ptr(obj)
    }
}

pub fn zim_IntlListFormatter___construct(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    unsafe {
    let this = this_ptr(execute_data);
    let obj = fetch_intl_object(this);
    let mut locale: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut locale_len: usize = 0;
    let mut type_: i64 = 0; // ULISTFMT_TYPE_AND
    let mut width: i64 = 0; // ULISTFMT_WIDTH_WIDE
    intl_errors_reset(err_ptr(&mut *(obj)));
    if zend_parse_parameters(
        num_args(execute_data),
        b"s|ll\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut locale,
        &raw mut locale_len,
        &raw mut type_,
        &raw mut width,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::ptr_is_present((*obj).handle.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"IntlListFormatter object is already constructed\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return;
    }
    if php_zend_type_core::value_is_zero(locale_len) {
        locale = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    if !crate::intl_core::listfmt_locale_len_valid(locale_len) {
        zend_argument_value_error(
            1,
            b"must be less than or equal to %d characters\0".as_ptr()
                as *const ::core::ffi::c_char,
            156i32,
        );
        return;
    }
    if libc_strlen(uloc_getISO3Language(locale)) == 0 {
        let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        zend_spprintf(
            &raw mut msg,
            0,
            b"\"%s\" is invalid\0".as_ptr() as *const ::core::ffi::c_char,
            locale,
        );
        zend_argument_value_error(1, b"%s\0".as_ptr() as *const ::core::ffi::c_char, msg);
        _efree(msg as *mut ::core::ffi::c_void);
        return;
    }
    if !crate::intl_core::listfmt_option_valid(type_) {
        zend_argument_value_error(2, b"must be one of IntlListFormatter::TYPE_AND, IntlListFormatter::TYPE_OR, or IntlListFormatter::TYPE_UNITS\0".as_ptr() as *const ::core::ffi::c_char);
        return;
    }
    if !crate::intl_core::listfmt_option_valid(width) {
        zend_argument_value_error(3, b"must be one of IntlListFormatter::WIDTH_WIDE, IntlListFormatter::WIDTH_SHORT, or IntlListFormatter::WIDTH_NARROW\0".as_ptr() as *const ::core::ffi::c_char);
        return;
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    (*obj).handle = ulistfmt_openForType(locale, type_ as i32, width as i32, &raw mut status)
        as *mut ::core::ffi::c_void;
    if php_zend_type_core::value_is_positive(status) {
        intl_error_set(
            ::core::ptr::null_mut(),
            status,
            b"Constructor failed\0".as_ptr() as *const ::core::ffi::c_char,
        );
        zend_throw_exception(
            IntlException_ce_ptr.get() as *mut _,
            b"Constructor failed\0".as_ptr() as *const ::core::ffi::c_char,
            0,
        );
    }
    }
}

pub fn zim_IntlListFormatter_format(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let this = this_ptr(execute_data);
    let obj = fetch_intl_object(this);
    let mut ht: *mut zend_array = ::core::ptr::null_mut();
    if zend_parse_parameters(
        num_args(execute_data),
        b"h\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut ht,
    ) == FAILURE
    {
        return;
    }
    intl_errors_reset(err_ptr(&mut *(obj)));
    if php_zend_type_core::ptr_is_absent((*obj).handle.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Found unconstructed IntlListFormatter\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    let count = zend_hash_num_elements(&*(ht));
    if php_zend_type_core::value_is_zero(count) {
        retval_empty_string(return_value);
        return;
    }
    let items = _safe_emalloc(count as usize, 8, 0) as *mut *const u16;
    let item_lengths = _safe_emalloc(count as usize, 4, 0) as *mut i32;
    let mut i: u32 = 0;
    let mut failed = false;
    hash_foreach_val(ht, |val| {
        if failed {
            return;
        }
        let val = zval_deref(val);
        let (str_val, tmp_str) = zval_get_tmp_string(val);
        if !eg_exception().is_null() {
            zend_tmp_string_release(tmp_str);
            failed = true;
            return;
        }
        let mut ustr: *mut u16 = ::core::ptr::null_mut();
        let mut ustr_len: i32 = 0;
        let mut status: UErrorCode = U_ZERO_ERROR;
        intl_convert_utf8_to_utf16(
            &raw mut ustr,
            &raw mut ustr_len,
            zstr_val(str_val),
            zstr_len(str_val),
            &raw mut status,
        );
        zend_tmp_string_release(tmp_str);
        if php_zend_type_core::value_is_positive(status) {
            for j in 0..i {
                _efree(*items.add(j as usize) as *mut ::core::ffi::c_void);
            }
            intl_errors_set(
                err_ptr(&mut *(obj)),
                status,
                b"Failed to convert string to UTF-16\0".as_ptr() as *const ::core::ffi::c_char,
            );
            failed = true;
            return;
        }
        *items.add(i as usize) = ustr;
        *item_lengths.add(i as usize) = ustr_len;
        i += 1;
    });
    if failed {
        _efree(items as *mut ::core::ffi::c_void);
        _efree(item_lengths as *mut ::core::ffi::c_void);
        if eg_exception().is_null() {
            retval_bool(&mut *(return_value), false);
        }
        return;
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    let result_length = ulistfmt_format(
        (*obj).handle as *const UListFormatter,
        items,
        item_lengths,
        count as i32,
        ::core::ptr::null_mut(),
        0,
        &raw mut status,
    );
    let mut result: *mut u16 = ::core::ptr::null_mut();
    if php_zend_type_core::value_is_positive(status) && status != U_BUFFER_OVERFLOW_ERROR {
        intl_errors_set(
            err_ptr(&mut *(obj)),
            status,
            b"Failed to format list\0".as_ptr() as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
    } else {
        status = U_ZERO_ERROR;
        result = _safe_emalloc((result_length + 1) as usize, 2, 0) as *mut u16;
        ulistfmt_format(
            (*obj).handle as *const UListFormatter,
            items,
            item_lengths,
            count as i32,
            result,
            result_length,
            &raw mut status,
        );
        if php_zend_type_core::value_is_positive(status) {
            _efree(result as *mut ::core::ffi::c_void);
            result = ::core::ptr::null_mut();
            intl_errors_set(
                err_ptr(&mut *(obj)),
                status,
                b"Failed to format list\0".as_ptr() as *const ::core::ffi::c_char,
            );
            retval_bool(&mut *(return_value), false);
        } else {
            let ret = intl_convert_utf16_to_utf8(result, result_length, &raw mut status);
            _efree(result as *mut ::core::ffi::c_void);
            result = ::core::ptr::null_mut();
            if php_zend_type_core::ptr_is_absent(ret.is_null()) {
                intl_errors_set(
                    err_ptr(&mut *(obj)),
                    status,
                    b"Failed to convert result to UTF-8\0".as_ptr()
                        as *const ::core::ffi::c_char,
                );
                retval_bool(&mut *(return_value), false);
            } else {
                retval_str(return_value, ret);
            }
        }
    }
    for j in 0..count {
        _efree(*items.add(j as usize) as *mut ::core::ffi::c_void);
    }
    _efree(items as *mut ::core::ffi::c_void);
    _efree(item_lengths as *mut ::core::ffi::c_void);
    }
}

pub fn zim_IntlListFormatter_getErrorCode(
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
    let obj = fetch_intl_object(this_ptr(execute_data));
    retval_long(&mut *(return_value), err_code(obj) as i64);
    }
}

pub fn zim_IntlListFormatter_getErrorMessage(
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
    let obj = fetch_intl_object(this_ptr(execute_data));
    let message = intl_error_get_message(err_ptr(&mut *(obj)));
    retval_str(return_value, message);
    }
}

// ---- arginfo (listformatter_arginfo.h, non-tentative returns) ----

pub static ARGINFO_CLASS_INTLLISTFORMATTER___CONSTRUCT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlListFormatter::TYPE_AND\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"width\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"IntlListFormatter::WIDTH_WIDE\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_INTLLISTFORMATTER_FORMAT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING | MAY_BE_FALSE, ::core::ptr::null()),
    arg_info(b"strings\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_ARRAY, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLLISTFORMATTER_GETERRORCODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_INTLLISTFORMATTER_GETERRORMESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);

static CLASS_INTLLISTFORMATTER_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 5]> = php_zend_helpers::SyncStatic([
    method_entry(b"__construct\0", Some(zim_IntlListFormatter___construct), &raw const ARGINFO_CLASS_INTLLISTFORMATTER___CONSTRUCT.0 as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC),
    method_entry(b"format\0", Some(zim_IntlListFormatter_format), &raw const ARGINFO_CLASS_INTLLISTFORMATTER_FORMAT.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorCode\0", Some(zim_IntlListFormatter_getErrorCode), &raw const ARGINFO_CLASS_INTLLISTFORMATTER_GETERRORCODE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorMessage\0", Some(zim_IntlListFormatter_getErrorMessage), &raw const ARGINFO_CLASS_INTLLISTFORMATTER_GETERRORMESSAGE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
]);

/// listformatter_register_class()
pub fn listformatter_register_class() {
    unsafe {
    let ce = register_internal_class(
        b"IntlListFormatter\0",
        &raw const CLASS_INTLLISTFORMATTER_METHODS as *const zend_function_entry,
        ZEND_ACC_FINAL | ZEND_ACC_NO_DYNAMIC_PROPERTIES | ZEND_ACC_NOT_SERIALIZABLE,
    );
    ListFormatter_ce_ptr.set(ce);
    for (name, value) in [
        (&b"TYPE_AND\0"[..], 0i64),
        (b"TYPE_OR\0", 1),
        (b"TYPE_UNITS\0", 2),
        (b"WIDTH_WIDE\0", 0),
        (b"WIDTH_SHORT\0", 1),
        (b"WIDTH_NARROW\0", 2),
    ] {
        declare_long_const(ce, name, value);
    }
    (*ce).create_object = Some(listformatter_create_object);
    php_zend_helpers::c_copy_nonoverlapping(
        &raw const std_object_handlers as *const _,
        LISTFORMATTER_HANDLERS.as_ptr(),
        1,
    );
    (*LISTFORMATTER_HANDLERS.as_ptr()).offset = INTL_OBJECT_ZO_OFFSET as i32;
    (*LISTFORMATTER_HANDLERS.as_ptr()).free_obj = Some(listformatter_free_obj);
    (*LISTFORMATTER_HANDLERS.as_ptr()).clone_obj = None;
    }
}
