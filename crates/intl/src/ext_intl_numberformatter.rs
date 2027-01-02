// Round 521 stage 4: hand translation of ext/intl/formatter/
// formatter_main.c, formatter_class.c, formatter_data.c,
// formatter_format.c, formatter_parse.c, formatter_attr.c +
// formatter_arginfo.h / formatter_functions_arginfo.h arginfo
// (php_intl_arginfo.h procedural variants). Upstream is C
// binding ICU unum_*; translated to Rust, ICU 74 C API bound
// (unum_*_74 / uloc_getISO3Language_74), ext/intl C/C++ never
// compiled/linked as-is. NumberFormatter_object layout is the
// stage-3 intl_object_layout (err@0, unum@16, zo@24, 80 bytes).

use crate::ext_intl_intl_convert::intl_convert_utf8_offset_to_utf16;
use php_zend_helpers::sys::{setlocale};
use crate::ext_intl_intl_convert::intl_convert_utf16_offset_to_utf8;
use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;
use crate::ext_intl_stage4_common::*;

#[repr(C)]
pub struct UNumberFormat {
    _private: [u8; 0],
}
const FORMAT_TYPE_DEFAULT: i64 = 0;
const FORMAT_TYPE_INT32: i64 = 1;
const FORMAT_TYPE_INT64: i64 = 2;
const FORMAT_TYPE_DOUBLE: i64 = 3;
const FORMAT_TYPE_CURRENCY: i64 = 4;
const UNUM_ROUNDING_INCREMENT: i64 = 12;
const UNUM_FORMAT_SYMBOL_COUNT: i64 = 18;
const U_UNSUPPORTED_ERROR: UErrorCode = 16;
const LC_NUMERIC: i32 = 1;

unsafe extern "C" {
    #[link_name = "unum_open_74"]
    fn unum_open(
        style: i32,
        pattern: *const u16,
        pattern_length: i32,
        locale: *const ::core::ffi::c_char,
        parse_error: *mut UParseError,
        status: *mut UErrorCode,
    ) -> *mut UNumberFormat;
    #[link_name = "unum_close_74"]
    fn unum_close(fmt: *mut UNumberFormat);
    #[link_name = "unum_clone_74"]
    fn unum_clone(fmt: *const UNumberFormat, status: *mut UErrorCode) -> *mut UNumberFormat;
    #[link_name = "unum_format_74"]
    fn unum_format(
        fmt: *const UNumberFormat,
        number: i32,
        result: *mut u16,
        result_length: i32,
        position: *mut ::core::ffi::c_void,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "unum_formatInt64_74"]
    fn unum_formatInt64(
        fmt: *const UNumberFormat,
        number: i64,
        result: *mut u16,
        result_length: i32,
        position: *mut ::core::ffi::c_void,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "unum_formatDouble_74"]
    fn unum_formatDouble(
        fmt: *const UNumberFormat,
        number: f64,
        result: *mut u16,
        result_length: i32,
        position: *mut ::core::ffi::c_void,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "unum_formatDoubleCurrency_74"]
    fn unum_formatDoubleCurrency(
        fmt: *const UNumberFormat,
        number: f64,
        currency: *const u16,
        result: *mut u16,
        result_length: i32,
        position: *mut ::core::ffi::c_void,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "unum_parse_74"]
    fn unum_parse(
        fmt: *const UNumberFormat,
        text: *const u16,
        text_length: i32,
        parse_pos: *mut i32,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "unum_parseInt64_74"]
    fn unum_parseInt64(
        fmt: *const UNumberFormat,
        text: *const u16,
        text_length: i32,
        parse_pos: *mut i32,
        status: *mut UErrorCode,
    ) -> i64;
    #[link_name = "unum_parseDouble_74"]
    fn unum_parseDouble(
        fmt: *const UNumberFormat,
        text: *const u16,
        text_length: i32,
        parse_pos: *mut i32,
        status: *mut UErrorCode,
    ) -> f64;
    #[link_name = "unum_parseDoubleCurrency_74"]
    fn unum_parseDoubleCurrency(
        fmt: *const UNumberFormat,
        text: *const u16,
        text_length: i32,
        parse_pos: *mut i32,
        currency: *mut u16,
        status: *mut UErrorCode,
    ) -> f64;
    #[link_name = "unum_getAttribute_74"]
    fn unum_getAttribute(fmt: *const UNumberFormat, attr: i32) -> i32;
    #[link_name = "unum_setAttribute_74"]
    fn unum_setAttribute(fmt: *mut UNumberFormat, attr: i32, new_value: i32);
    #[link_name = "unum_getDoubleAttribute_74"]
    fn unum_getDoubleAttribute(fmt: *const UNumberFormat, attr: i32) -> f64;
    #[link_name = "unum_setDoubleAttribute_74"]
    fn unum_setDoubleAttribute(fmt: *mut UNumberFormat, attr: i32, new_value: f64);
    #[link_name = "unum_getTextAttribute_74"]
    fn unum_getTextAttribute(
        fmt: *const UNumberFormat,
        tag: i32,
        result: *mut u16,
        result_length: i32,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "unum_setTextAttribute_74"]
    fn unum_setTextAttribute(
        fmt: *mut UNumberFormat,
        tag: i32,
        new_value: *const u16,
        new_value_length: i32,
        status: *mut UErrorCode,
    );
    #[link_name = "unum_getSymbol_74"]
    fn unum_getSymbol(
        fmt: *const UNumberFormat,
        symbol: i32,
        buffer: *mut u16,
        size: i32,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "unum_setSymbol_74"]
    fn unum_setSymbol(
        fmt: *mut UNumberFormat,
        symbol: i32,
        value: *const u16,
        value_length: i32,
        status: *mut UErrorCode,
    );
    #[link_name = "unum_toPattern_74"]
    fn unum_toPattern(
        fmt: *const UNumberFormat,
        is_pretty: bool,
        result: *mut u16,
        result_length: i32,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "unum_applyPattern_74"]
    fn unum_applyPattern(
        fmt: *mut UNumberFormat,
        localized: bool,
        pattern: *const u16,
        pattern_length: i32,
        parse_error: *mut UParseError,
        status: *mut UErrorCode,
    );
    #[link_name = "unum_getLocaleByType_74"]
    fn unum_getLocaleByType(
        fmt: *const UNumberFormat,
        locale_type: i32,
        status: *mut UErrorCode,
    ) -> *const ::core::ffi::c_char;
}

pub static NumberFormatter_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());
static NUMBERFORMATTER_HANDLERS: php_zend_helpers::SyncCell<zend_object_handlers> = php_zend_helpers::SyncCell::new(zend_object_handlers {
    offset: 0,
    _pad: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    rest: [::core::ptr::null_mut(); 22],
});

fn unum_of(nfo: &mut intl_object_layout) -> *mut UNumberFormat {
    (*nfo).handle as *mut UNumberFormat
}
fn fetch_fmt(object: *mut zval) -> *mut intl_object_layout {
    fetch_constructed(object, b"Found unconstructed NumberFormatter\0")
    }

// ---- formatter_data.c / formatter_class.c ----

fn formatter_data_init(nfo: *mut intl_object_layout) {
    unsafe {
    (*nfo).handle = ::core::ptr::null_mut();
    intl_error_reset(err_ptr(&mut *(nfo)) as *mut intl_error);
    }
}
fn formatter_data_free(nfo: *mut intl_object_layout) {
    unsafe {
    if php_zend_type_core::ptr_is_present((*nfo).handle.is_null()) {
        unum_close(unum_of(&mut *(nfo)));
    }
    (*nfo).handle = ::core::ptr::null_mut();
    intl_error_reset(err_ptr(&mut *(nfo)) as *mut intl_error);
    }
}
fn numberformatter_object_free(object: *mut ::core::ffi::c_void) {
    {
    let nfo = (object as *mut u8).wrapping_sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
    zend_object_std_dtor(zo_ptr(nfo));
    formatter_data_free(nfo);
    }
}
fn numberformatter_object_create(
    ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    {
    let intern = zend_object_alloc(INTL_OBJECT_SIZE, ce);
    formatter_data_init(intern);
    zend_object_std_init(zo_ptr(intern), ce);
    object_properties_init(zo_ptr(intern), ce);
    zo_ptr(intern)
    }
}
fn numberformatter_object_clone(
    object: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let nfo = (object as *mut u8).sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
    let ce = *((object as *const u8).add(16) as *const *mut zend_class_entry);
    let new_obj = numberformatter_object_create(ce);
    let new_nfo = (new_obj as *mut u8).sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
    zend_objects_clone_members(zo_ptr(new_nfo), zo_ptr(nfo));
    if php_zend_type_core::ptr_is_present((*nfo).handle.is_null()) {
        let mut error: UErrorCode = U_ZERO_ERROR;
        (*new_nfo).handle = unum_clone(unum_of(&mut *(nfo)), &raw mut error) as *mut ::core::ffi::c_void;
        if php_zend_type_core::value_is_positive(error) {
            zend_throw_error(
                ::core::ptr::null_mut(),
                b"Failed to clone NumberFormatter\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
    } else {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Cannot clone uninitialized NumberFormatter\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
    }
    new_obj
    }
}

// ---- formatter_main.c ----

fn numfmt_ctor(execute_data: *mut zend_execute_data, return_value: *mut zval) -> i32 {
    unsafe {
    let mut locale: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut pattern: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut locale_len: usize = 0;
    let mut pattern_len: usize = 0;
    let mut style: i64 = 0;
    let mut spattern: *mut u16 = ::core::ptr::null_mut();
    let mut spattern_len: i32 = 0;
    reset_global_error();
    if zend_parse_parameters(
        num_args(execute_data),
        b"sl|s!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut locale,
        &raw mut locale_len,
        &raw mut style,
        &raw mut pattern,
        &raw mut pattern_len,
    ) == FAILURE
    {
        return FAILURE;
    }
    if intl_check_locale_len(locale_len) {
        return FAILURE;
    }
    let nfo = fetch_and_reset(return_value);
    if php_zend_type_core::ptr_is_present((*nfo).handle.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"NumberFormatter object is already constructed\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    if php_zend_type_core::ptr_is_present(pattern.is_null()) && php_zend_type_core::value_is_positive(pattern_len) {
        intl_convert_utf8_to_utf16(&raw mut spattern, &raw mut spattern_len, pattern, pattern_len, err_code_ptr(&mut *(nfo)));
        if ctor_check_status(nfo, b"error converting pattern to UTF-16\0") {
            return FAILURE;
        }
    }
    if php_zend_type_core::value_is_zero(locale_len) {
        locale = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    if libc_strlen(uloc_getISO3Language(locale)) == 0 {
        // zend_argument_value_error(1, "\"%s\" is invalid", locale)
        let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        zend_spprintf(
            &raw mut msg,
            0,
            b"\"%s\" is invalid\0".as_ptr() as *const ::core::ffi::c_char,
            locale,
        );
        zend_argument_value_error(1, b"%s\0".as_ptr() as *const ::core::ffi::c_char, msg);
        _efree(msg as *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(spattern.is_null()) {
            _efree(spattern as *mut ::core::ffi::c_void);
        }
        return FAILURE;
    }
    let canonicalized = canonicalize_locale_string(locale);
    let final_locale = if php_zend_type_core::ptr_is_absent(canonicalized.is_null()) { locale } else { canonicalized };
    (*nfo).handle = unum_open(
        style as i32,
        spattern,
        spattern_len,
        final_locale,
        ::core::ptr::null_mut(),
        err_code_ptr(&mut *(nfo)),
    ) as *mut ::core::ffi::c_void;
    if php_zend_type_core::ptr_is_present(spattern.is_null()) {
        _efree(spattern as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(canonicalized.is_null()) {
        _efree(canonicalized as *mut ::core::ffi::c_void);
    }
    if ctor_check_status(nfo, b"number formatter creation failed\0") {
        return FAILURE;
    }
    SUCCESS
    }
}
#[no_mangle]

pub fn zif_numfmt_create(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    object_init_ex(return_value, NumberFormatter_ce_ptr.get());
    if numfmt_ctor(execute_data, return_value) == FAILURE {
        zval_ptr_dtor(return_value);
        retval_null(&mut *(return_value));
    }
    }
}

pub fn zim_NumberFormatter___construct(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    unsafe {
    let globals = intl_globals.as_ptr() as *mut u8;
    let old_use_exception = *globals.add(56);
    let old_error_level = *(globals.add(48) as *const i64);
    *globals.add(56) = 1;
    *(globals.add(48) as *mut i64) = 0;
    let this = this_ptr(execute_data);
    numfmt_ctor(execute_data, this);
    *globals.add(56) = old_use_exception;
    *(globals.add(48) as *mut i64) = old_error_level;
    }
}
#[no_mangle]

pub fn zif_numfmt_get_error_code(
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
        NumberFormatter_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let nfo = fetch_intl_object(object);
    retval_long(&mut *(return_value), err_code(nfo) as i64);
    }
}
#[no_mangle]

pub fn zif_numfmt_get_error_message(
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
        NumberFormatter_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let nfo = fetch_intl_object(object);
    let message = intl_error_get_message(err_ptr(&mut *(nfo)));
    retval_str(return_value, message);
    }
}

// ---- formatter_format.c ----
#[no_mangle]

pub fn zif_numfmt_format(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut number: *mut zval = ::core::ptr::null_mut();
    let mut type_: i64 = FORMAT_TYPE_DEFAULT;
    let mut format_buf = [0u16; 32];
    let mut formatted: *mut u16 = format_buf.as_mut_ptr();
    let mut formatted_len: i32 = 32;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"On|l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        NumberFormatter_ce_ptr.get(),
        &raw mut number,
        &raw mut type_,
    ) == FAILURE
    {
        return;
    }
    let nfo = fetch_fmt(object);
    if php_zend_type_core::ptr_is_absent(nfo.is_null()) {
        return;
    }
    if type_ == FORMAT_TYPE_DEFAULT {
        type_ = if (*number).u1 & 0xff == IS_LONG {
            FORMAT_TYPE_INT64
        } else {
            FORMAT_TYPE_DOUBLE
        };
    }
    match type_ {
        FORMAT_TYPE_INT32 => {
            convert_to_long(number);
            formatted_len = unum_format(unum_of(&mut *(nfo)), (*number).value.lval as i32, formatted, formatted_len, ::core::ptr::null_mut(), err_code_ptr(&mut *(nfo)));
            if err_code(nfo) == U_BUFFER_OVERFLOW_ERROR {
                intl_error_reset(err_ptr(&mut *(nfo)) as *mut intl_error);
                formatted = eumalloc(formatted_len);
                formatted_len = unum_format(unum_of(&mut *(nfo)), (*number).value.lval as i32, formatted, formatted_len, ::core::ptr::null_mut(), err_code_ptr(&mut *(nfo)));
                if err_code(nfo) > 0 {
                    _efree(formatted as *mut ::core::ffi::c_void);
                    formatted = format_buf.as_mut_ptr();
                }
            }
            if check_status(nfo, b"Number formatting failed\0", return_value) {
                return;
            }
        }
        FORMAT_TYPE_INT64 => {
            let value: i64 = if (*number).u1 & 0xff == IS_DOUBLE {
                f64::from_bits((*number).value.lval as u64) as i64
            } else {
                (*number).value.lval
            };
            formatted_len = unum_formatInt64(unum_of(&mut *(nfo)), value, formatted, formatted_len, ::core::ptr::null_mut(), err_code_ptr(&mut *(nfo)));
            if err_code(nfo) == U_BUFFER_OVERFLOW_ERROR {
                intl_error_reset(err_ptr(&mut *(nfo)) as *mut intl_error);
                formatted = eumalloc(formatted_len);
                formatted_len = unum_formatInt64(unum_of(&mut *(nfo)), value, formatted, formatted_len, ::core::ptr::null_mut(), err_code_ptr(&mut *(nfo)));
                if err_code(nfo) > 0 {
                    _efree(formatted as *mut ::core::ffi::c_void);
                    formatted = format_buf.as_mut_ptr();
                }
            }
            if check_status(nfo, b"Number formatting failed\0", return_value) {
                return;
            }
        }
        FORMAT_TYPE_DOUBLE => {
            convert_to_double(number);
            let value = f64::from_bits((*number).value.lval as u64);
            formatted_len = unum_formatDouble(unum_of(&mut *(nfo)), value, formatted, formatted_len, ::core::ptr::null_mut(), err_code_ptr(&mut *(nfo)));
            if err_code(nfo) == U_BUFFER_OVERFLOW_ERROR {
                intl_error_reset(err_ptr(&mut *(nfo)) as *mut intl_error);
                formatted = eumalloc(formatted_len);
                unum_formatDouble(unum_of(&mut *(nfo)), value, formatted, formatted_len, ::core::ptr::null_mut(), err_code_ptr(&mut *(nfo)));
                if err_code(nfo) > 0 {
                    _efree(formatted as *mut ::core::ffi::c_void);
                    formatted = format_buf.as_mut_ptr();
                }
            }
            if check_status(nfo, b"Number formatting failed\0", return_value) {
                return;
            }
        }
        FORMAT_TYPE_CURRENCY => {
            if !this_ptr(execute_data).is_null() {
                let mut space: *const ::core::ffi::c_char = ::core::ptr::null();
                let class_name = get_active_class_name(&raw mut space);
                let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
                zend_spprintf(&raw mut msg, 0, b"cannot be NumberFormatter::TYPE_CURRENCY constant, use %s%sformatCurrency() method instead\0".as_ptr() as *const ::core::ffi::c_char, class_name, space);
                zend_argument_value_error(2, b"%s\0".as_ptr() as *const ::core::ffi::c_char, msg);
                _efree(msg as *mut ::core::ffi::c_void);
            } else {
                zend_argument_value_error(3, b"cannot be NumberFormatter::TYPE_CURRENCY constant, use numfmt_format_currency() function instead\0".as_ptr() as *const ::core::ffi::c_char);
            }
            return;
        }
        _ => {
            let arg = if this_ptr(execute_data).is_null() { 3 } else { 2 };
            zend_argument_value_error(arg, b"must be a NumberFormatter::TYPE_* constant\0".as_ptr() as *const ::core::ffi::c_char);
            return;
        }
    }
    retval_utf8(nfo, formatted, formatted_len, formatted != format_buf.as_mut_ptr(), return_value);
    }
}
#[no_mangle]

pub fn zif_numfmt_format_currency(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut number: f64 = 0.0;
    let mut format_buf = [0u16; 32];
    let mut formatted: *mut u16 = format_buf.as_mut_ptr();
    let mut formatted_len: i32 = 32;
    let mut currency: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut currency_len: usize = 0;
    let mut scurrency: *mut u16 = ::core::ptr::null_mut();
    let mut scurrency_len: i32 = 0;
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Ods\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        NumberFormatter_ce_ptr.get(),
        &raw mut number,
        &raw mut currency,
        &raw mut currency_len,
    ) == FAILURE
    {
        return;
    }
    let nfo = fetch_fmt(object);
    if php_zend_type_core::ptr_is_absent(nfo.is_null()) {
        return;
    }
    intl_convert_utf8_to_utf16(&raw mut scurrency, &raw mut scurrency_len, currency, currency_len, err_code_ptr(&mut *(nfo)));
    if check_status(nfo, b"Currency conversion to UTF-16 failed\0", return_value) {
        return;
    }
    formatted_len = unum_formatDoubleCurrency(unum_of(&mut *(nfo)), number, scurrency, formatted, formatted_len, ::core::ptr::null_mut(), err_code_ptr(&mut *(nfo)));
    if err_code(nfo) == U_BUFFER_OVERFLOW_ERROR {
        intl_error_reset(err_ptr(&mut *(nfo)) as *mut intl_error);
        formatted = eumalloc(formatted_len);
        unum_formatDoubleCurrency(unum_of(&mut *(nfo)), number, scurrency, formatted, formatted_len, ::core::ptr::null_mut(), err_code_ptr(&mut *(nfo)));
    }
    if err_code(nfo) > 0 {
        intl_error_set_code(::core::ptr::null_mut(), err_code(nfo));
        intl_errors_set_custom_msg(err_ptr(&mut *(nfo)), b"Number formatting failed\0".as_ptr() as *const ::core::ffi::c_char);
        retval_bool(&mut *(return_value), false);
        if formatted != format_buf.as_mut_ptr() {
            _efree(formatted as *mut ::core::ffi::c_void);
        }
    } else {
        retval_utf8(nfo, formatted, formatted_len, formatted != format_buf.as_mut_ptr(), return_value);
    }
    if php_zend_type_core::ptr_is_present(scurrency.is_null()) {
        _efree(scurrency as *mut ::core::ffi::c_void);
    }
    }
}

// ---- formatter_parse.c ----
#[no_mangle]

pub fn zif_numfmt_parse(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut type_: i64 = FORMAT_TYPE_DOUBLE;
    let mut sstr: *mut u16 = ::core::ptr::null_mut();
    let mut sstr_len: i32 = 0;
    let mut str_: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut str_len: usize = 0;
    let mut position: i32 = 0;
    let mut zposition: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Os|lz\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        NumberFormatter_ce_ptr.get(),
        &raw mut str_,
        &raw mut str_len,
        &raw mut type_,
        &raw mut zposition,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(zposition.is_null()) && (*zposition).u1 & 0xff == IS_NULL {
        zposition = ::core::ptr::null_mut();
    }
    if php_zend_type_core::ptr_is_present(zposition.is_null()) {
        position = zval_get_long(zposition) as i32;
    }
    let nfo = fetch_fmt(object);
    if php_zend_type_core::ptr_is_absent(nfo.is_null()) {
        return;
    }
    intl_convert_utf8_to_utf16(&raw mut sstr, &raw mut sstr_len, str_, str_len, err_code_ptr(&mut *(nfo)));
    if check_status(nfo, b"String conversion to UTF-16 failed\0", return_value) {
        return;
    }
    if php_zend_type_core::ptr_is_present(zposition.is_null())
        && !intl_convert_utf8_offset_to_utf16(str_, str_len, &raw mut position, err_code_ptr(&mut *(nfo)))
    {
        _efree(sstr as *mut ::core::ffi::c_void);
        check_status(nfo, b"Invalid UTF-8 offset\0", return_value);
        return;
    }
    // ICU_LOCALE_BUG workaround: LC_NUMERIC=C during parse.
    let oldlocale = _estrdup(setlocale(LC_NUMERIC, ::core::ptr::null()));
    setlocale(LC_NUMERIC, b"C\0".as_ptr() as *const ::core::ffi::c_char);
    let position_p: *mut i32 = if php_zend_type_core::ptr_is_absent(zposition.is_null()) { ::core::ptr::null_mut() } else { &raw mut position };
    let mut bad_type = false;
    match type_ {
        FORMAT_TYPE_INT32 => {
            let val32 = unum_parse(unum_of(&mut *(nfo)), sstr, sstr_len, position_p, err_code_ptr(&mut *(nfo)));
            retval_long(&mut *(return_value), val32 as i64);
        }
        FORMAT_TYPE_INT64 => {
            let val64 = unum_parseInt64(unum_of(&mut *(nfo)), sstr, sstr_len, position_p, err_code_ptr(&mut *(nfo)));
            retval_long(&mut *(return_value), val64);
        }
        FORMAT_TYPE_DOUBLE => {
            let val = unum_parseDouble(unum_of(&mut *(nfo)), sstr, sstr_len, position_p, err_code_ptr(&mut *(nfo)));
            retval_double(&mut *(return_value), val);
        }
        FORMAT_TYPE_CURRENCY => {
            if !this_ptr(execute_data).is_null() {
                let mut space: *const ::core::ffi::c_char = ::core::ptr::null();
                let class_name = get_active_class_name(&raw mut space);
                let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
                zend_spprintf(&raw mut msg, 0, b"cannot be NumberFormatter::TYPE_CURRENCY constant, use %s%sparseCurrency() method instead\0".as_ptr() as *const ::core::ffi::c_char, class_name, space);
                zend_argument_value_error(2, b"%s\0".as_ptr() as *const ::core::ffi::c_char, msg);
                _efree(msg as *mut ::core::ffi::c_void);
            } else {
                zend_argument_value_error(3, b"cannot be NumberFormatter::TYPE_CURRENCY constant, use numfmt_parse_currency() function instead\0".as_ptr() as *const ::core::ffi::c_char);
            }
            bad_type = true;
        }
        _ => {
            let arg = if this_ptr(execute_data).is_null() { 3 } else { 2 };
            zend_argument_value_error(arg, b"must be a NumberFormatter::TYPE_* constant\0".as_ptr() as *const ::core::ffi::c_char);
            bad_type = true;
        }
    }
    if !bad_type && php_zend_type_core::ptr_is_present(zposition.is_null()) {
        position = intl_convert_utf16_offset_to_utf8(sstr, sstr_len, position);
        try_assign_ref_long(zposition, position as i64);
    }
    setlocale(LC_NUMERIC, oldlocale);
    _efree(oldlocale as *mut ::core::ffi::c_void);
    if php_zend_type_core::ptr_is_present(sstr.is_null()) {
        _efree(sstr as *mut ::core::ffi::c_void);
    }
    if !bad_type {
        check_status(nfo, b"Number parsing failed\0", return_value);
    }
    }
}
#[no_mangle]

pub fn zif_numfmt_parse_currency(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut currency = [0u16; 5];
    let mut sstr: *mut u16 = ::core::ptr::null_mut();
    let mut sstr_len: i32 = 0;
    let mut str_: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut str_len: usize = 0;
    let mut position: i32 = 0;
    let mut zcurrency: *mut zval = ::core::ptr::null_mut();
    let mut zposition: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Osz|z\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        NumberFormatter_ce_ptr.get(),
        &raw mut str_,
        &raw mut str_len,
        &raw mut zcurrency,
        &raw mut zposition,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::ptr_is_present(zposition.is_null()) && (*zposition).u1 & 0xff == IS_NULL {
        zposition = ::core::ptr::null_mut();
    }
    let nfo = fetch_fmt(object);
    if php_zend_type_core::ptr_is_absent(nfo.is_null()) {
        return;
    }
    intl_convert_utf8_to_utf16(&raw mut sstr, &raw mut sstr_len, str_, str_len, err_code_ptr(&mut *(nfo)));
    if check_status(nfo, b"String conversion to UTF-16 failed\0", return_value) {
        return;
    }
    if php_zend_type_core::ptr_is_present(zposition.is_null()) {
        position = zval_get_long(zposition) as i32;
        if !intl_convert_utf8_offset_to_utf16(str_, str_len, &raw mut position, err_code_ptr(&mut *(nfo))) {
            _efree(sstr as *mut ::core::ffi::c_void);
            check_status(nfo, b"Invalid UTF-8 offset\0", return_value);
            return;
        }
    }
    let position_p: *mut i32 = if php_zend_type_core::ptr_is_absent(zposition.is_null()) { ::core::ptr::null_mut() } else { &raw mut position };
    let number = unum_parseDoubleCurrency(unum_of(&mut *(nfo)), sstr, sstr_len, position_p, currency.as_mut_ptr(), err_code_ptr(&mut *(nfo)));
    if php_zend_type_core::ptr_is_present(zposition.is_null()) {
        position = intl_convert_utf16_offset_to_utf8(sstr, sstr_len, position);
        try_assign_ref_long(zposition, position as i64);
    }
    if php_zend_type_core::ptr_is_present(sstr.is_null()) {
        _efree(sstr as *mut ::core::ffi::c_void);
    }
    if check_status(nfo, b"Number parsing failed\0", return_value) {
        return;
    }
    let mut currency_len = 0i32;
    while currency[currency_len as usize] != 0 {
        currency_len += 1;
    }
    let u8str = intl_convert_utf16_to_utf8(currency.as_ptr(), currency_len, err_code_ptr(&mut *(nfo)));
    if check_status(nfo, b"Currency conversion to UTF-8 failed\0", return_value) {
        return;
    }
    try_assign_ref_new_str(zcurrency, u8str);
    retval_double(&mut *(return_value), number);
    }
}

// ---- formatter_attr.c ----

fn is_int_attribute(attribute: i64) -> bool {
    matches!(attribute, 0..=11 | 13..=19)
}
#[no_mangle]

pub fn zif_numfmt_get_attribute(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut attribute: i64 = 0;
    reset_global_error();
    if zend_parse_method_parameters(num_args(execute_data), this_ptr(execute_data), b"Ol\0".as_ptr() as *const ::core::ffi::c_char, &raw mut object, NumberFormatter_ce_ptr.get(), &raw mut attribute) == FAILURE {
        return;
    }
    let nfo = fetch_fmt(object);
    if php_zend_type_core::ptr_is_absent(nfo.is_null()) {
        return;
    }
    if is_int_attribute(attribute) {
        let value = unum_getAttribute(unum_of(&mut *(nfo)), attribute as i32);
        if value == -1 {
            *err_code_ptr(&mut *(nfo)) = U_UNSUPPORTED_ERROR;
        } else {
            retval_long(&mut *(return_value), value as i64);
        }
    } else if attribute == UNUM_ROUNDING_INCREMENT {
        let value = unum_getDoubleAttribute(unum_of(&mut *(nfo)), attribute as i32);
        if value == -1.0 {
            *err_code_ptr(&mut *(nfo)) = U_UNSUPPORTED_ERROR;
        } else {
            retval_double(&mut *(return_value), value);
        }
    } else {
        *err_code_ptr(&mut *(nfo)) = U_UNSUPPORTED_ERROR;
    }
    check_status(nfo, b"Error getting attribute value\0", return_value);
    }
}
#[no_mangle]

pub fn zif_numfmt_set_attribute(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut attribute: i64 = 0;
    let mut value: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(num_args(execute_data), this_ptr(execute_data), b"Oln\0".as_ptr() as *const ::core::ffi::c_char, &raw mut object, NumberFormatter_ce_ptr.get(), &raw mut attribute, &raw mut value) == FAILURE {
        return;
    }
    let nfo = fetch_fmt(object);
    if php_zend_type_core::ptr_is_absent(nfo.is_null()) {
        return;
    }
    if is_int_attribute(attribute) {
        unum_setAttribute(unum_of(&mut *(nfo)), attribute as i32, zval_get_long(value) as i32);
    } else if attribute == UNUM_ROUNDING_INCREMENT {
        unum_setDoubleAttribute(unum_of(&mut *(nfo)), attribute as i32, zval_get_double(value));
    } else {
        *err_code_ptr(&mut *(nfo)) = U_UNSUPPORTED_ERROR;
    }
    if check_status(nfo, b"Error setting attribute value\0", return_value) {
        return;
    }
    retval_bool(&mut *(return_value), true);
    }
}

/// Shared getTextAttribute/getSymbol/getPattern buffer dance:
/// call f(buf, size, status) -> length, grow once on overflow.
fn get_utf16_value<F: FnMut(*mut u16, i32, *mut UErrorCode) -> i32>(
    nfo: *mut intl_object_layout,
    buf_size: i32,
    mut f: F,
    err_msg: &[u8],
    return_value: *mut zval,
) {
    unsafe {
    let mut value_buf = [0u16; 64];
    let mut value: *mut u16 = value_buf.as_mut_ptr();
    let mut length = f(value, buf_size, err_code_ptr(&mut *(nfo)));
    if err_code(nfo) == U_BUFFER_OVERFLOW_ERROR && length >= buf_size {
        length += 1;
        *err_code_ptr(&mut *(nfo)) = U_ZERO_ERROR;
        value = eumalloc(length);
        length = f(value, length, err_code_ptr(&mut *(nfo)));
        if err_code(nfo) > 0 {
            _efree(value as *mut ::core::ffi::c_void);
            value = value_buf.as_mut_ptr();
        }
    }
    if check_status(nfo, err_msg, return_value) {
        if value != value_buf.as_mut_ptr() {
            _efree(value as *mut ::core::ffi::c_void);
        }
        return;
    }
    retval_utf8(nfo, value, length, value != value_buf.as_mut_ptr(), return_value);
    }
}
#[no_mangle]

pub fn zif_numfmt_get_text_attribute(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut attribute: i64 = 0;
    reset_global_error();
    if zend_parse_method_parameters(num_args(execute_data), this_ptr(execute_data), b"Ol\0".as_ptr() as *const ::core::ffi::c_char, &raw mut object, NumberFormatter_ce_ptr.get(), &raw mut attribute) == FAILURE {
        return;
    }
    let nfo = fetch_fmt(object);
    if php_zend_type_core::ptr_is_absent(nfo.is_null()) {
        return;
    }
    get_utf16_value(nfo, 64, |buf, size, status| unum_getTextAttribute(unum_of(&mut *(nfo)), attribute as i32, buf, size, status), b"Error getting attribute value\0", return_value);
    }
}
#[no_mangle]

pub fn zif_numfmt_set_text_attribute(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut attribute: i64 = 0;
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut len: usize = 0;
    let mut svalue: *mut u16 = ::core::ptr::null_mut();
    let mut slength: i32 = 0;
    reset_global_error();
    if zend_parse_method_parameters(num_args(execute_data), this_ptr(execute_data), b"Ols\0".as_ptr() as *const ::core::ffi::c_char, &raw mut object, NumberFormatter_ce_ptr.get(), &raw mut attribute, &raw mut value, &raw mut len) == FAILURE {
        return;
    }
    let nfo = fetch_fmt(object);
    if php_zend_type_core::ptr_is_absent(nfo.is_null()) {
        return;
    }
    intl_convert_utf8_to_utf16(&raw mut svalue, &raw mut slength, value, len, err_code_ptr(&mut *(nfo)));
    if check_status(nfo, b"Error converting attribute value to UTF-16\0", return_value) {
        return;
    }
    unum_setTextAttribute(unum_of(&mut *(nfo)), attribute as i32, svalue, slength, err_code_ptr(&mut *(nfo)));
    if php_zend_type_core::ptr_is_present(svalue.is_null()) {
        _efree(svalue as *mut ::core::ffi::c_void);
    }
    if check_status(nfo, b"Error setting text attribute\0", return_value) {
        return;
    }
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_numfmt_get_symbol(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut symbol: i64 = 0;
    reset_global_error();
    if zend_parse_method_parameters(num_args(execute_data), this_ptr(execute_data), b"Ol\0".as_ptr() as *const ::core::ffi::c_char, &raw mut object, NumberFormatter_ce_ptr.get(), &raw mut symbol) == FAILURE {
        return;
    }
    if symbol >= UNUM_FORMAT_SYMBOL_COUNT || php_zend_type_core::value_is_negative(symbol) {
        intl_error_set(::core::ptr::null_mut(), U_ILLEGAL_ARGUMENT_ERROR, b"invalid symbol value\0".as_ptr() as *const ::core::ffi::c_char);
        retval_bool(&mut *(return_value), false);
        return;
    }
    let nfo = fetch_fmt(object);
    if php_zend_type_core::ptr_is_absent(nfo.is_null()) {
        return;
    }
    get_utf16_value(nfo, 4, |buf, size, status| unum_getSymbol(unum_of(&mut *(nfo)), symbol as i32, buf, size, status), b"Error getting symbol value\0", return_value);
    }
}
#[no_mangle]

pub fn zif_numfmt_set_symbol(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut symbol: i64 = 0;
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut value_len: usize = 0;
    let mut svalue: *mut u16 = ::core::ptr::null_mut();
    let mut slength: i32 = 0;
    reset_global_error();
    if zend_parse_method_parameters(num_args(execute_data), this_ptr(execute_data), b"Ols\0".as_ptr() as *const ::core::ffi::c_char, &raw mut object, NumberFormatter_ce_ptr.get(), &raw mut symbol, &raw mut value, &raw mut value_len) == FAILURE {
        return;
    }
    if symbol >= UNUM_FORMAT_SYMBOL_COUNT || php_zend_type_core::value_is_negative(symbol) {
        intl_error_set(::core::ptr::null_mut(), U_ILLEGAL_ARGUMENT_ERROR, b"invalid symbol value\0".as_ptr() as *const ::core::ffi::c_char);
        retval_bool(&mut *(return_value), false);
        return;
    }
    let nfo = fetch_fmt(object);
    if php_zend_type_core::ptr_is_absent(nfo.is_null()) {
        return;
    }
    intl_convert_utf8_to_utf16(&raw mut svalue, &raw mut slength, value, value_len, err_code_ptr(&mut *(nfo)));
    if check_status(nfo, b"Error converting symbol value to UTF-16\0", return_value) {
        return;
    }
    unum_setSymbol(unum_of(&mut *(nfo)), symbol as i32, svalue, slength, err_code_ptr(&mut *(nfo)));
    if php_zend_type_core::ptr_is_present(svalue.is_null()) {
        _efree(svalue as *mut ::core::ffi::c_void);
    }
    if check_status(nfo, b"Error setting symbol value\0", return_value) {
        return;
    }
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_numfmt_get_pattern(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    reset_global_error();
    if zend_parse_method_parameters(num_args(execute_data), this_ptr(execute_data), b"O\0".as_ptr() as *const ::core::ffi::c_char, &raw mut object, NumberFormatter_ce_ptr.get()) == FAILURE {
        return;
    }
    let nfo = fetch_fmt(object);
    if php_zend_type_core::ptr_is_absent(nfo.is_null()) {
        return;
    }
    get_utf16_value(nfo, 64, |buf, size, status| unum_toPattern(unum_of(&mut *(nfo)), false, buf, size, status), b"Error getting formatter pattern\0", return_value);
    }
}
#[no_mangle]

pub fn zif_numfmt_set_pattern(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut value_len: usize = 0;
    let mut slength: i32 = 0;
    let mut svalue: *mut u16 = ::core::ptr::null_mut();
    let mut spattern_error = UParseError { line: 0, offset: 0, pre_context: [0; 16], post_context: [0; 16] };
    reset_global_error();
    if zend_parse_method_parameters(num_args(execute_data), this_ptr(execute_data), b"Os\0".as_ptr() as *const ::core::ffi::c_char, &raw mut object, NumberFormatter_ce_ptr.get(), &raw mut value, &raw mut value_len) == FAILURE {
        return;
    }
    let nfo = fetch_fmt(object);
    if php_zend_type_core::ptr_is_absent(nfo.is_null()) {
        return;
    }
    intl_convert_utf8_to_utf16(&raw mut svalue, &raw mut slength, value, value_len, err_code_ptr(&mut *(nfo)));
    if check_status(nfo, b"Error converting pattern to UTF-16\0", return_value) {
        return;
    }
    unum_applyPattern(unum_of(&mut *(nfo)), false, svalue, slength, &raw mut spattern_error, err_code_ptr(&mut *(nfo)));
    if php_zend_type_core::ptr_is_present(svalue.is_null()) {
        _efree(svalue as *mut ::core::ffi::c_void);
    }
    if err_code(nfo) > 0 {
        let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        zend_spprintf(&raw mut msg, 0, b"Error setting pattern value at line %d, offset %d\0".as_ptr() as *const ::core::ffi::c_char, spattern_error.line, spattern_error.offset);
        intl_errors_set_custom_msg(err_ptr(&mut *(nfo)), msg);
        _efree(msg as *mut ::core::ffi::c_void);
        retval_bool(&mut *(return_value), false);
        return;
    }
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_numfmt_get_locale(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut type_: i64 = 0; // ULOC_ACTUAL_LOCALE
    reset_global_error();
    if zend_parse_method_parameters(num_args(execute_data), this_ptr(execute_data), b"O|l\0".as_ptr() as *const ::core::ffi::c_char, &raw mut object, NumberFormatter_ce_ptr.get(), &raw mut type_) == FAILURE {
        return;
    }
    let nfo = fetch_fmt(object);
    if php_zend_type_core::ptr_is_absent(nfo.is_null()) {
        return;
    }
    let loc = unum_getLocaleByType(unum_of(&mut *(nfo)), type_ as i32, err_code_ptr(&mut *(nfo)));
    if check_status(nfo, b"Error getting locale\0", return_value) {
        return;
    }
    retval_stringl(return_value, loc, libc_strlen(loc));
    }
}

// ---- class registration (formatter_class.c + arginfo) ----

static CLASS_NUMBERFORMATTER_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 18]> = php_zend_helpers::SyncStatic([
    method_entry(b"__construct\0", Some(zim_NumberFormatter___construct), &raw const ARGINFO_CLASS_NUMBERFORMATTER___CONSTRUCT.0 as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC),
    method_entry(b"create\0", Some(zif_numfmt_create), &raw const ARGINFO_CLASS_NUMBERFORMATTER_CREATE.0 as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC | ZEND_ACC_STATIC),
    method_entry(b"format\0", Some(zif_numfmt_format), &raw const ARGINFO_CLASS_NUMBERFORMATTER_FORMAT.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"parse\0", Some(zif_numfmt_parse), &raw const ARGINFO_CLASS_NUMBERFORMATTER_PARSE.0 as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC),
    method_entry(b"formatCurrency\0", Some(zif_numfmt_format_currency), &raw const ARGINFO_CLASS_NUMBERFORMATTER_FORMATCURRENCY.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"parseCurrency\0", Some(zif_numfmt_parse_currency), &raw const ARGINFO_CLASS_NUMBERFORMATTER_PARSECURRENCY.0 as *const zend_internal_arg_info, 3, ZEND_ACC_PUBLIC),
    method_entry(b"setAttribute\0", Some(zif_numfmt_set_attribute), &raw const ARGINFO_CLASS_NUMBERFORMATTER_SETATTRIBUTE.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"getAttribute\0", Some(zif_numfmt_get_attribute), &raw const ARGINFO_CLASS_NUMBERFORMATTER_GETATTRIBUTE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setTextAttribute\0", Some(zif_numfmt_set_text_attribute), &raw const ARGINFO_CLASS_NUMBERFORMATTER_SETTEXTATTRIBUTE.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"getTextAttribute\0", Some(zif_numfmt_get_text_attribute), &raw const ARGINFO_CLASS_NUMBERFORMATTER_GETTEXTATTRIBUTE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setSymbol\0", Some(zif_numfmt_set_symbol), &raw const ARGINFO_CLASS_NUMBERFORMATTER_SETSYMBOL.0 as *const zend_internal_arg_info, 2, ZEND_ACC_PUBLIC),
    method_entry(b"getSymbol\0", Some(zif_numfmt_get_symbol), &raw const ARGINFO_CLASS_NUMBERFORMATTER_GETSYMBOL.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"setPattern\0", Some(zif_numfmt_set_pattern), &raw const ARGINFO_CLASS_NUMBERFORMATTER_SETPATTERN.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getPattern\0", Some(zif_numfmt_get_pattern), &raw const ARGINFO_CLASS_NUMBERFORMATTER_GETPATTERN.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getLocale\0", Some(zif_numfmt_get_locale), &raw const ARGINFO_CLASS_NUMBERFORMATTER_GETLOCALE.0 as *const zend_internal_arg_info, 1, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorCode\0", Some(zif_numfmt_get_error_code), &raw const ARGINFO_CLASS_NUMBERFORMATTER_GETERRORCODE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry(b"getErrorMessage\0", Some(zif_numfmt_get_error_message), &raw const ARGINFO_CLASS_NUMBERFORMATTER_GETERRORMESSAGE.0 as *const zend_internal_arg_info, 0, ZEND_ACC_PUBLIC),
    method_entry_end(),
]);

/// formatter_register_class()
pub fn formatter_register_class() {
    unsafe {
    let ce = register_internal_class(
        b"NumberFormatter\0",
        &raw const CLASS_NUMBERFORMATTER_METHODS as *const zend_function_entry,
        ZEND_ACC_NOT_SERIALIZABLE,
    );
    NumberFormatter_ce_ptr.set(ce);
    // 83 typed int constants (formatter_arginfo.h order, ICU
    // values measured from oracle --re intl).
    for (name, value) in [
        (&b"PATTERN_DECIMAL\0"[..], 0i64), (b"DECIMAL\0", 1),
        (b"DECIMAL_COMPACT_SHORT\0", 14), (b"DECIMAL_COMPACT_LONG\0", 15),
        (b"CURRENCY\0", 2), (b"PERCENT\0", 3), (b"SCIENTIFIC\0", 4),
        (b"SPELLOUT\0", 5), (b"ORDINAL\0", 6), (b"DURATION\0", 7),
        (b"PATTERN_RULEBASED\0", 9), (b"IGNORE\0", 0),
        (b"CURRENCY_ISO\0", 10), (b"CURRENCY_PLURAL\0", 11),
        (b"CURRENCY_ACCOUNTING\0", 12), (b"CASH_CURRENCY\0", 13),
        (b"CURRENCY_STANDARD\0", 16), (b"DEFAULT_STYLE\0", 1),
        (b"ROUND_CEILING\0", 0), (b"ROUND_FLOOR\0", 1),
        (b"ROUND_DOWN\0", 2), (b"ROUND_UP\0", 3),
        (b"ROUND_TOWARD_ZERO\0", 2), (b"ROUND_AWAY_FROM_ZERO\0", 3),
        (b"ROUND_HALFEVEN\0", 4), (b"ROUND_HALFODD\0", 8),
        (b"ROUND_HALFDOWN\0", 5), (b"ROUND_HALFUP\0", 6),
        (b"PAD_BEFORE_PREFIX\0", 0), (b"PAD_AFTER_PREFIX\0", 1),
        (b"PAD_BEFORE_SUFFIX\0", 2), (b"PAD_AFTER_SUFFIX\0", 3),
        (b"PARSE_INT_ONLY\0", 0), (b"GROUPING_USED\0", 1),
        (b"DECIMAL_ALWAYS_SHOWN\0", 2), (b"MAX_INTEGER_DIGITS\0", 3),
        (b"MIN_INTEGER_DIGITS\0", 4), (b"INTEGER_DIGITS\0", 5),
        (b"MAX_FRACTION_DIGITS\0", 6), (b"MIN_FRACTION_DIGITS\0", 7),
        (b"FRACTION_DIGITS\0", 8), (b"MULTIPLIER\0", 9),
        (b"GROUPING_SIZE\0", 10), (b"ROUNDING_MODE\0", 11),
        (b"ROUNDING_INCREMENT\0", 12), (b"FORMAT_WIDTH\0", 13),
        (b"PADDING_POSITION\0", 14), (b"SECONDARY_GROUPING_SIZE\0", 15),
        (b"SIGNIFICANT_DIGITS_USED\0", 16), (b"MIN_SIGNIFICANT_DIGITS\0", 17),
        (b"MAX_SIGNIFICANT_DIGITS\0", 18), (b"LENIENT_PARSE\0", 19),
        (b"POSITIVE_PREFIX\0", 0), (b"POSITIVE_SUFFIX\0", 1),
        (b"NEGATIVE_PREFIX\0", 2), (b"NEGATIVE_SUFFIX\0", 3),
        (b"PADDING_CHARACTER\0", 4), (b"CURRENCY_CODE\0", 5),
        (b"DEFAULT_RULESET\0", 6), (b"PUBLIC_RULESETS\0", 7),
        (b"DECIMAL_SEPARATOR_SYMBOL\0", 0), (b"GROUPING_SEPARATOR_SYMBOL\0", 1),
        (b"PATTERN_SEPARATOR_SYMBOL\0", 2), (b"PERCENT_SYMBOL\0", 3),
        (b"ZERO_DIGIT_SYMBOL\0", 4), (b"DIGIT_SYMBOL\0", 5),
        (b"MINUS_SIGN_SYMBOL\0", 6), (b"PLUS_SIGN_SYMBOL\0", 7),
        (b"CURRENCY_SYMBOL\0", 8), (b"INTL_CURRENCY_SYMBOL\0", 9),
        (b"MONETARY_SEPARATOR_SYMBOL\0", 10), (b"EXPONENTIAL_SYMBOL\0", 11),
        (b"PERMILL_SYMBOL\0", 12), (b"PAD_ESCAPE_SYMBOL\0", 13),
        (b"INFINITY_SYMBOL\0", 14), (b"NAN_SYMBOL\0", 15),
        (b"SIGNIFICANT_DIGIT_SYMBOL\0", 16), (b"MONETARY_GROUPING_SEPARATOR_SYMBOL\0", 17),
        (b"TYPE_DEFAULT\0", 0), (b"TYPE_INT32\0", 1),
        (b"TYPE_INT64\0", 2), (b"TYPE_DOUBLE\0", 3),
    ] {
        declare_long_const(ce, name, value);
    }
    // TYPE_CURRENCY is #[Deprecated(since: '8.3')].
    let type_currency = declare_long_const_flags(
        ce,
        b"TYPE_CURRENCY\0",
        FORMAT_TYPE_CURRENCY,
        ZEND_ACC_PUBLIC | ZEND_ACC_DEPRECATED,
    );
    add_deprecated_since_83(type_currency);
    (*ce).create_object = Some(numberformatter_object_create);
    (*ce).default_object_handlers =
        (NUMBERFORMATTER_HANDLERS.as_ptr() as *const _) as *const ::core::ffi::c_void;
    php_zend_helpers::c_copy_nonoverlapping(
        &raw const std_object_handlers as *const _,
        NUMBERFORMATTER_HANDLERS.as_ptr(),
        1,
    );
    (*NUMBERFORMATTER_HANDLERS.as_ptr()).offset = INTL_OBJECT_ZO_OFFSET as i32;
    (*NUMBERFORMATTER_HANDLERS.as_ptr()).clone_obj = Some(numberformatter_object_clone);
    (*NUMBERFORMATTER_HANDLERS.as_ptr()).free_obj = Some(numberformatter_object_free);
    }
}
pub static ARGINFO_CLASS_NUMBERFORMATTER___CONSTRUCT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"style\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_NUMBERFORMATTER_CREATE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info_obj(2usize as *const ::core::ffi::c_char, b"NumberFormatter\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL|TENTATIVE, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"style\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_NUMBERFORMATTER_FORMAT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_FALSE|TENTATIVE, ::core::ptr::null()),
    arg_info(b"num\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG|MAY_BE_DOUBLE, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"NumberFormatter::TYPE_DEFAULT\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_NUMBERFORMATTER_PARSE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG|MAY_BE_DOUBLE|MAY_BE_FALSE|TENTATIVE, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"NumberFormatter::TYPE_DOUBLE\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_NUMBERFORMATTER_FORMATCURRENCY: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_FALSE|TENTATIVE, ::core::ptr::null()),
    arg_info(b"amount\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
    arg_info(b"currency\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_NUMBERFORMATTER_PARSECURRENCY: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_DOUBLE|MAY_BE_FALSE|TENTATIVE, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"currency\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_NUMBERFORMATTER_SETATTRIBUTE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL|TENTATIVE, ::core::ptr::null()),
    arg_info(b"attribute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"value\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG|MAY_BE_DOUBLE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_NUMBERFORMATTER_GETATTRIBUTE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG|MAY_BE_DOUBLE|MAY_BE_FALSE|TENTATIVE, ::core::ptr::null()),
    arg_info(b"attribute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_NUMBERFORMATTER_SETTEXTATTRIBUTE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL|TENTATIVE, ::core::ptr::null()),
    arg_info(b"attribute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"value\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_NUMBERFORMATTER_GETTEXTATTRIBUTE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_FALSE|TENTATIVE, ::core::ptr::null()),
    arg_info(b"attribute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_NUMBERFORMATTER_SETSYMBOL: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL|TENTATIVE, ::core::ptr::null()),
    arg_info(b"symbol\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"value\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_NUMBERFORMATTER_GETSYMBOL: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_FALSE|TENTATIVE, ::core::ptr::null()),
    arg_info(b"symbol\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_NUMBERFORMATTER_SETPATTERN: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_BOOL|TENTATIVE, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_NUMBERFORMATTER_GETPATTERN: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_FALSE|TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_NUMBERFORMATTER_GETLOCALE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_FALSE|TENTATIVE, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"ULOC_ACTUAL_LOCALE\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_CLASS_NUMBERFORMATTER_GETERRORCODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_LONG|TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_CLASS_NUMBERFORMATTER_GETERRORMESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([
    arg_info(0usize as *const ::core::ffi::c_char, MAY_BE_STRING|TENTATIVE, ::core::ptr::null()),
]);
pub static ARGINFO_NUMFMT_CREATE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info_obj(2usize as *const ::core::ffi::c_char, b"NumberFormatter\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_NULL, ::core::ptr::null()),
    arg_info(b"locale\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"style\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_NULL, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_NUMFMT_FORMAT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"NumberFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"num\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG|MAY_BE_DOUBLE, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"NumberFormatter::TYPE_DEFAULT\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_NUMFMT_PARSE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG|MAY_BE_DOUBLE|MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"NumberFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"NumberFormatter::TYPE_DOUBLE\0".as_ptr() as *const ::core::ffi::c_char),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_NUMFMT_FORMAT_CURRENCY: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"NumberFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"amount\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_DOUBLE, ::core::ptr::null()),
    arg_info(b"currency\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_NUMFMT_PARSE_CURRENCY: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_DOUBLE|MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"NumberFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(b"currency\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF, ::core::ptr::null()),
    arg_info(b"offset\0".as_ptr() as *const ::core::ffi::c_char, PASS_BY_REF, b"null\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_NUMFMT_SET_ATTRIBUTE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"NumberFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"attribute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"value\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG|MAY_BE_DOUBLE, ::core::ptr::null()),
]);
pub static ARGINFO_NUMFMT_GET_ATTRIBUTE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_LONG|MAY_BE_DOUBLE|MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"NumberFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"attribute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_NUMFMT_SET_TEXT_ATTRIBUTE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"NumberFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"attribute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"value\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_NUMFMT_GET_TEXT_ATTRIBUTE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"NumberFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"attribute\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_NUMFMT_SET_SYMBOL: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(3usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"NumberFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"symbol\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info(b"value\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_NUMFMT_GET_SYMBOL: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"NumberFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"symbol\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
]);
pub static ARGINFO_NUMFMT_SET_PATTERN: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(2usize as *const ::core::ffi::c_char, MAY_BE_BOOL, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"NumberFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"pattern\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
]);
pub static ARGINFO_NUMFMT_GET_PATTERN: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"NumberFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_NUMFMT_GET_LOCALE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING|MAY_BE_FALSE, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"NumberFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
    arg_info(b"type\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_LONG, b"ULOC_ACTUAL_LOCALE\0".as_ptr() as *const ::core::ffi::c_char),
]);
pub static ARGINFO_NUMFMT_GET_ERROR_CODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_LONG, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"NumberFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
pub static ARGINFO_NUMFMT_GET_ERROR_MESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(1usize as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info_obj(b"formatter\0".as_ptr() as *const ::core::ffi::c_char, b"NumberFormatter\0".as_ptr() as *const ::core::ffi::c_char, 0, ::core::ptr::null()),
]);
