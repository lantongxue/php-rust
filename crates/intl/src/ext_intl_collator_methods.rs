// Round 520 stage 3: hand translation of ext/intl/collator/
// collator_create.c, collator_compare.c, collator_attr.c,
// collator_locale.c, collator_error.c, collator_sort.c,
// collator_convert.c, collator_is_numeric.c. Upstream is C
// binding ICU ucol_*; translated to Rust, ICU 74 C API bound
// (ucol_*_74 / u_isspace_74), ext/intl C/C++ never
// compiled/linked as-is.

use php_zend_helpers::OffsetFromExt as _;
use crate::ext_intl_collator_collator_class::Collator_ce_ptr;
use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;

pub type UCollator = php_zend_layout::Ucollator;

const COLLATOR_SORT_REGULAR: i64 = 0;
const COLLATOR_SORT_STRING: i64 = 1;
const COLLATOR_SORT_NUMERIC: i64 = 2;
const E_WARNING: i32 = 1 << 1;
const IS_DOUBLE_TYPE: u8 = 5;

unsafe extern "C" {
    #[link_name = "ucol_open_74"]
    fn ucol_open(
        loc: *const ::core::ffi::c_char,
        status: *mut UErrorCode,
    ) -> *mut UCollator;
    #[link_name = "ucol_close_74"]
    fn ucol_close(coll: *mut UCollator);
    #[link_name = "ucol_strcoll_74"]
    fn ucol_strcoll(
        coll: *const UCollator,
        source: *const u16,
        source_length: i32,
        target: *const u16,
        target_length: i32,
    ) -> i32;
    #[link_name = "ucol_getAttribute_74"]
    fn ucol_getAttribute(
        coll: *const UCollator,
        attr: i32,
        status: *mut UErrorCode,
    ) -> i32;
    #[link_name = "ucol_setAttribute_74"]
    fn ucol_setAttribute(
        coll: *mut UCollator,
        attr: i32,
        value: i32,
        status: *mut UErrorCode,
    );
    #[link_name = "ucol_getStrength_74"]
    fn ucol_getStrength(coll: *const UCollator) -> i32;
    #[link_name = "ucol_setStrength_74"]
    fn ucol_setStrength(coll: *mut UCollator, strength: i32);
    #[link_name = "ucol_getLocaleByType_74"]
    fn ucol_getLocaleByType(
        coll: *const UCollator,
        locale_type: i32,
        status: *mut UErrorCode,
    ) -> *const ::core::ffi::c_char;
    #[link_name = "ucol_getSortKey_74"]
    fn ucol_getSortKey(
        coll: *const UCollator,
        source: *const u16,
        source_length: i32,
        result: *mut u8,
        result_length: i32,
    ) -> i32;
    #[link_name = "u_isspace_74"]
    fn u_isspace(c: i32) -> bool;
}

// intl_globals.get() offsets: current_collator@0, compare_func@16,
// error_level@48, use_exceptions@56.
pub fn globals_current_collator() -> *mut UCollator {
    unsafe {
    *(intl_globals.as_ptr() as *mut u8 as *const *mut UCollator)
    }
}
fn set_globals_current_collator(v: *mut UCollator) {
    unsafe {
    *(intl_globals.as_ptr() as *mut u8 as *mut *mut UCollator) = v;
    }
}
type CompareFunc = unsafe extern "C" fn(*mut zval, *mut zval, *mut zval) -> i32;
fn globals_compare_func() -> CompareFunc {
    unsafe {
    *((intl_globals.as_ptr() as *mut u8).add(16) as *const CompareFunc)
    }
}
fn set_globals_compare_func(f: CompareFunc) {
    unsafe {
    *((intl_globals.as_ptr() as *mut u8).add(16) as *mut CompareFunc) = f;
    }
}

/// collator_check_initialized()
fn collator_check_initialized(co: *mut intl_object_layout) -> i32 {
    unsafe {
    if php_zend_type_core::ptr_is_absent((*co).handle.is_null()) {
        intl_error_set_code(::core::ptr::null_mut(), err_code(co));
        intl_errors_set_custom_msg(
            err_ptr(&mut *(co)),
            b"Object not initialized\0".as_ptr() as *const ::core::ffi::c_char,
        );
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Object not initialized\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    SUCCESS
    }
}

/// COLLATOR_CHECK_STATUS: true = failed (RETURN_FALSE done)
fn collator_check_status(
    co: *mut intl_object_layout,
    msg: &[u8],
    return_value: *mut zval,
) -> bool {
    unsafe {
    intl_error_set_code(::core::ptr::null_mut(), err_code(co));
    if err_code(co) > 0 {
        intl_errors_set_custom_msg(err_ptr(&mut *(co)), msg.as_ptr() as *const ::core::ffi::c_char);
        retval_bool(&mut *(return_value), false);
        return true;
    }
    false
    }
}

// ---- collator_create.c ----

fn collator_ctor(execute_data: *mut zend_execute_data, return_value: *mut zval) -> i32 {
    unsafe {
    let mut locale: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut locale_len: usize = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"s\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut locale,
        &raw mut locale_len,
    ) == FAILURE
    {
        return FAILURE;
    }
    // INTL_CHECK_LOCALE_LEN_OR_FAILURE
    if intl_check_locale_len(locale_len) {
        return FAILURE;
    }
    let co = fetch_and_reset(return_value);
    if php_zend_type_core::ptr_is_present((*co).handle.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Collator object is already constructed\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    if php_zend_type_core::value_is_zero(locale_len) {
        locale = intl_locale_get_default() as *mut ::core::ffi::c_char;
    }
    (*co).handle = ucol_open(locale, err_code_ptr(&mut *(co))) as *mut ::core::ffi::c_void;
    // INTL_CTOR_CHECK_STATUS(co, "unable to open ICU collator")
    intl_error_set_code(::core::ptr::null_mut(), err_code(co));
    if err_code(co) > 0 {
        intl_errors_set_custom_msg(
            err_ptr(&mut *(co)),
            b"unable to open ICU collator\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    SUCCESS
    }
}
#[no_mangle]

pub fn zif_collator_create(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    object_init_ex(return_value, Collator_ce_ptr.get());
    if collator_ctor(execute_data, return_value) == FAILURE {
        zval_ptr_dtor(return_value);
        retval_null(&mut *(return_value));
    }
    }
}

pub fn zim_Collator___construct(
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
    collator_ctor(execute_data, this);
    *globals.add(56) = old_use_exception;
    *(globals.add(48) as *mut i64) = old_error_level;
    }
}

// ---- collator_compare.c ----
#[no_mangle]

pub fn zif_collator_compare(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut str1: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut str2: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut str1_len: usize = 0;
    let mut str2_len: usize = 0;
    let mut ustr1: *mut u16 = ::core::ptr::null_mut();
    let mut ustr2: *mut u16 = ::core::ptr::null_mut();
    let mut ustr1_len: i32 = 0;
    let mut ustr2_len: i32 = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Oss\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Collator_ce_ptr.get(),
        &raw mut str1,
        &raw mut str1_len,
        &raw mut str2,
        &raw mut str2_len,
    ) == FAILURE
    {
        return;
    }
    let co = fetch_and_reset(object);
    if collator_check_initialized(co) == FAILURE {
        return;
    }
    intl_convert_utf8_to_utf16(
        &raw mut ustr1,
        &raw mut ustr1_len,
        str1,
        str1_len,
        err_code_ptr(&mut *(co)),
    );
    if err_code(co) > 0 {
        intl_error_set_code(::core::ptr::null_mut(), err_code(co));
        intl_errors_set_custom_msg(
            err_ptr(&mut *(co)),
            b"Error converting first argument to UTF-16\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(ustr1.is_null()) {
            _efree(ustr1 as *mut ::core::ffi::c_void);
        }
        retval_bool(&mut *(return_value), false);
        return;
    }
    intl_convert_utf8_to_utf16(
        &raw mut ustr2,
        &raw mut ustr2_len,
        str2,
        str2_len,
        err_code_ptr(&mut *(co)),
    );
    if err_code(co) > 0 {
        intl_error_set_code(::core::ptr::null_mut(), err_code(co));
        intl_errors_set_custom_msg(
            err_ptr(&mut *(co)),
            b"Error converting second argument to UTF-16\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        if php_zend_type_core::ptr_is_present(ustr1.is_null()) {
            _efree(ustr1 as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::ptr_is_present(ustr2.is_null()) {
            _efree(ustr2 as *mut ::core::ffi::c_void);
        }
        retval_bool(&mut *(return_value), false);
        return;
    }
    let result = ucol_strcoll(
        (*co).handle as *const UCollator,
        ustr1,
        ustr1_len,
        ustr2,
        ustr2_len,
    );
    if php_zend_type_core::ptr_is_present(ustr1.is_null()) {
        _efree(ustr1 as *mut ::core::ffi::c_void);
    }
    if php_zend_type_core::ptr_is_present(ustr2.is_null()) {
        _efree(ustr2 as *mut ::core::ffi::c_void);
    }
    retval_long(&mut *(return_value), result as i64);
    }
}

// ---- collator_attr.c ----
#[no_mangle]

pub fn zif_collator_get_attribute(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut attribute: i64 = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Ol\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Collator_ce_ptr.get(),
        &raw mut attribute,
    ) == FAILURE
    {
        return;
    }
    let co = fetch_and_reset(object);
    if collator_check_initialized(co) == FAILURE {
        return;
    }
    let value = ucol_getAttribute(
        (*co).handle as *const UCollator,
        attribute as i32,
        err_code_ptr(&mut *(co)),
    );
    if collator_check_status(co, b"Error getting attribute value\0", return_value) {
        return;
    }
    retval_long(&mut *(return_value), value as i64);
    }
}
#[no_mangle]

pub fn zif_collator_set_attribute(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut attribute: i64 = 0;
    let mut value: i64 = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Oll\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Collator_ce_ptr.get(),
        &raw mut attribute,
        &raw mut value,
    ) == FAILURE
    {
        return;
    }
    let co = fetch_and_reset(object);
    if collator_check_initialized(co) == FAILURE {
        return;
    }
    ucol_setAttribute(
        (*co).handle as *mut UCollator,
        attribute as i32,
        value as i32,
        err_code_ptr(&mut *(co)),
    );
    if collator_check_status(co, b"Error setting attribute value\0", return_value) {
        return;
    }
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_collator_get_strength(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"O\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Collator_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let co = fetch_and_reset(object);
    if collator_check_initialized(co) == FAILURE {
        return;
    }
    retval_long(&mut *(return_value), ucol_getStrength((*co).handle as *const UCollator) as i64);
    }
}
#[no_mangle]

pub fn zif_collator_set_strength(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut strength: i64 = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Ol\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Collator_ce_ptr.get(),
        &raw mut strength,
    ) == FAILURE
    {
        return;
    }
    let co = fetch_and_reset(object);
    if collator_check_initialized(co) == FAILURE {
        return;
    }
    ucol_setStrength((*co).handle as *mut UCollator, strength as i32);
    retval_bool(&mut *(return_value), true);
    }
}

// ---- collator_locale.c ----
#[no_mangle]

pub fn zif_collator_get_locale(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut type_: i64 = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Ol\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Collator_ce_ptr.get(),
        &raw mut type_,
    ) == FAILURE
    {
        return;
    }
    let co = fetch_and_reset(object);
    if collator_check_initialized(co) == FAILURE {
        return;
    }
    let locale_name = ucol_getLocaleByType(
        (*co).handle as *const UCollator,
        type_ as i32,
        err_code_ptr(&mut *(co)),
    );
    if collator_check_status(co, b"Error getting locale by type\0", return_value) {
        return;
    }
    retval_stringl(return_value, locale_name, libc_strlen(locale_name));
    }
}

// ---- collator_error.c ----
#[no_mangle]

pub fn zif_collator_get_error_code(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"O\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Collator_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let co = fetch_intl_object(object);
    retval_long(&mut *(return_value), err_code(co) as i64);
    }
}
#[no_mangle]

pub fn zif_collator_get_error_message(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"O\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Collator_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let co = fetch_intl_object(object);
    let message = intl_error_get_message(err_ptr(&mut *(co)));
    retval_str(return_value, message);
    }
}

// ---- collator_is_numeric.c ----

fn collator_u_strtod(nptr: *const u16, endptr: *mut *const u16) -> f64 {
    unsafe {
    let mut u = nptr;
    let mut c = *u;
    let mut any = false;
    while u_isspace(c as i32) {
        u = u.add(1);
        c = *u;
    }
    let nstart = u;
    if c == 0x2D || c == 0x2B {
        u = u.add(1);
        c = *u;
    }
    while (0x30..=0x39).contains(&c) {
        any = true;
        u = u.add(1);
        c = *u;
    }
    if c == 0x2E {
        u = u.add(1);
        c = *u;
        while (0x30..=0x39).contains(&c) {
            any = true;
            u = u.add(1);
            c = *u;
        }
    }
    if (c == 0x65 || c == 0x45) && any {
        let e = u;
        let mut any_exp = false;
        u = u.add(1);
        c = *u;
        if c == 0x2D || c == 0x2B {
            u = u.add(1);
            c = *u;
        }
        while (0x30..=0x39).contains(&c) {
            any_exp = true;
            u = u.add(1);
            c = *u;
        }
        if !any_exp {
            u = e;
        }
    }
    if any {
        let length = u.c_offset_from(nstart) as usize;
        let mut buf = [0u8; 64];
        let numbuf: *mut u8 = if length < buf.len() {
            buf.as_mut_ptr()
        } else {
            _emalloc(length + 1) as *mut u8
        };
        let mut p = nstart;
        let mut bufpos = numbuf;
        while p < u {
            *bufpos = *p as u8;
            bufpos = bufpos.add(1);
            p = p.add(1);
        }
        *bufpos = 0;
        let value = zend_strtod(numbuf as *const ::core::ffi::c_char, ::core::ptr::null_mut());
        if numbuf != buf.as_mut_ptr() {
            _efree(numbuf as *mut ::core::ffi::c_void);
        }
        if php_zend_type_core::ptr_is_present(endptr.is_null()) {
            *endptr = u;
        }
        return value;
    }
    if php_zend_type_core::ptr_is_present(endptr.is_null()) {
        *endptr = nptr;
    }
    0.0
    }
}

fn collator_u_strtol(
    nptr: *const u16,
    endptr: *mut *const u16,
    mut base: i32,
    erange: *mut bool,
) -> i64 {
    unsafe {
    let mut s = nptr;
    let mut c: u16;
    let mut neg = false;
    *erange = false;
    if php_zend_type_core::ptr_is_absent(s.is_null()) {
        *erange = true;
        if php_zend_type_core::ptr_is_present(endptr.is_null()) {
            *endptr = ::core::ptr::null();
        }
        return 0;
    }
    loop {
        c = *s;
        s = s.add(1);
        if !u_isspace(c as i32) {
            break;
        }
    }
    if c == 0x2D {
        neg = true;
        c = *s;
        s = s.add(1);
    } else if c == 0x2B {
        c = *s;
        s = s.add(1);
    }
    if (php_zend_type_core::value_is_zero(base) || base == 16) && c == 0x30 && (*s == 0x78 || *s == 0x58) {
        c = *s.add(1);
        s = s.add(2);
        base = 16;
    }
    if php_zend_type_core::value_is_zero(base) {
        base = if c == 0x30 { 8 } else { 10 };
    }
    let mut cutoff: u64 = if neg {
        (i64::MIN as u64).wrapping_neg()
    } else {
        i64::MAX as u64
    };
    let cutlim = (cutoff % base as u64) as u16;
    cutoff /= base as u64;
    let mut acc: u64 = 0;
    let mut any: i32 = 0;
    loop {
        if (0x30..=0x39).contains(&c) {
            c -= 0x30;
        } else if (0x41..=0x5A).contains(&c) {
            c -= 0x41 - 10;
        } else if (0x61..=0x7A).contains(&c) {
            c -= 0x61 - 10;
        } else {
            break;
        }
        if c >= base as u16 {
            break;
        }
        if php_zend_type_core::value_is_negative(any) || acc > cutoff || (acc == cutoff && c > cutlim) {
            any = -1;
        } else {
            any = 1;
            acc = acc * base as u64 + c as u64;
        }
        c = *s;
        s = s.add(1);
    }
    if php_zend_type_core::value_is_negative(any) {
        acc = if neg { i64::MIN as u64 } else { i64::MAX as u64 };
        *erange = true;
    } else if neg {
        acc = acc.wrapping_neg();
    }
    if php_zend_type_core::ptr_is_present(endptr.is_null()) {
        *endptr = if php_zend_type_core::value_is_nonzero(any) { s.sub(1) } else { nptr };
    }
    acc as i64
    }
}

fn collator_skip_ws(mut end_ptr: *const u16) -> *const u16 {
    unsafe {
    while u_isspace(*end_ptr as i32) {
        end_ptr = end_ptr.add(1);
    }
    end_ptr
    }
}

/// collator_is_numeric(): returns IS_LONG / IS_DOUBLE / 0
pub fn collator_is_numeric(
    str_: *mut u16,
    length: i32,
    lval: *mut i64,
    dval: *mut f64,
    allow_errors: bool,
) -> u8 {
    if php_zend_type_core::value_is_zero(length) {
        return 0;
    }
    let mut erange = false;
    let mut end_ptr_long: *const u16 = ::core::ptr::null();
    let mut end_ptr_double: *const u16 = ::core::ptr::null();
    let local_lval = collator_u_strtol(str_, &raw mut end_ptr_long, 10, &raw mut erange);
    if !erange {
        end_ptr_long = collator_skip_ws(end_ptr_long);
        if end_ptr_long == str_.wrapping_add(length as usize) {
            if php_zend_type_core::ptr_is_present(lval.is_null()) {
                php_zend_helpers::ptr_write(lval, local_lval);
            }
            return IS_LONG as u8;
        } else if end_ptr_long == str_ as *const u16
            && php_zend_helpers::ptr_read(end_ptr_long) != 0
            && php_zend_helpers::ptr_read(str_) != '.' as u16
            && php_zend_helpers::ptr_read(str_) != '-' as u16
        {
            return 0;
        }
    } else {
        end_ptr_long = ::core::ptr::null();
    }
    let local_dval = collator_u_strtod(str_, &raw mut end_ptr_double);
    if local_dval == 0.0 && end_ptr_double == str_ as *const u16 {
        end_ptr_double = ::core::ptr::null();
    } else {
        end_ptr_double = collator_skip_ws(end_ptr_double);
        if end_ptr_double == str_.wrapping_add(length as usize) {
            if !local_dval.is_finite() {
                return 0;
            }
            if php_zend_type_core::ptr_is_present(dval.is_null()) {
                php_zend_helpers::ptr_write(dval, local_dval);
            }
            return IS_DOUBLE_TYPE;
        }
    }
    if !allow_errors {
        return 0;
    }
    if end_ptr_double > end_ptr_long && php_zend_type_core::ptr_is_present(dval.is_null()) {
        php_zend_helpers::ptr_write(dval, local_dval);
        return IS_DOUBLE_TYPE;
    } else if php_zend_type_core::ptr_is_present(end_ptr_long.is_null()) && php_zend_type_core::ptr_is_present(lval.is_null()) {
        php_zend_helpers::ptr_write(lval, local_lval);
        return IS_LONG as u8;
    }
    0
    }

// ---- collator_convert.c ----

fn convert_hash_item_utf8_to_utf16(
    hash: *mut zend_array,
    hash_data: *mut zval,
    hash_key: *mut zend_string,
    hash_index: u64,
    status: *mut UErrorCode,
) {
    unsafe {
    if (*hash_data).u1 & 0xff != IS_STRING {
        return;
    }
    let old_val = zstr_val((*hash_data).value.str_0);
    let old_val_len = zstr_len((*hash_data).value.str_0);
    let zstr = intl_convert_utf8_to_utf16_zstr(old_val, old_val_len, status);
    if *status > 0 {
        return;
    }
    let mut znew_val = zval {
        value: zend_value { str_0: zstr },
        u1: IS_STRING_EX,
        u2: 0,
    };
    if php_zend_type_core::ptr_is_present(hash_key.is_null()) {
        zend_hash_update(hash, hash_key, &raw mut znew_val);
    } else {
        zend_hash_index_update(hash, hash_index, &raw mut znew_val);
    }
    }
}
fn convert_hash_item_utf16_to_utf8(
    hash: *mut zend_array,
    hash_data: *mut zval,
    hash_key: *mut zend_string,
    hash_index: u64,
    status: *mut UErrorCode,
) {
    unsafe {
    if (*hash_data).u1 & 0xff != IS_STRING {
        return;
    }
    let old_val = zstr_val((*hash_data).value.str_0);
    let old_val_len = zstr_len((*hash_data).value.str_0);
    let u8str = intl_convert_utf16_to_utf8(old_val as *const u16, (old_val_len / 2) as i32, status);
    if php_zend_type_core::ptr_is_absent(u8str.is_null()) {
        return;
    }
    let mut znew_val = zval {
        value: zend_value { str_0: u8str },
        u1: IS_STRING_EX,
        u2: 0,
    };
    if php_zend_type_core::ptr_is_present(hash_key.is_null()) {
        zend_hash_update(hash, hash_key, &raw mut znew_val);
    } else {
        zend_hash_index_update(hash, hash_index, &raw mut znew_val);
    }
    }
}
pub fn collator_convert_hash_from_utf8_to_utf16(
    hash: *mut zend_array,
    status: *mut UErrorCode,
) {
    hash_foreach_key_val(hash, |idx, key, val| {
        convert_hash_item_utf8_to_utf16(hash, val, key, idx, status);
        php_zend_helpers::ptr_read(status) <= 0
    });
    }
pub fn collator_convert_hash_from_utf16_to_utf8(
    hash: *mut zend_array,
    status: *mut UErrorCode,
) {
    hash_foreach_key_val(hash, |idx, key, val| {
        convert_hash_item_utf16_to_utf8(hash, val, key, idx, status);
        php_zend_helpers::ptr_read(status) <= 0
    });
    }

pub fn collator_convert_zstr_utf16_to_utf8(
    utf16_zval: *mut zval,
    rv: *mut zval,
) -> *mut zval {
    unsafe {
    let mut status: UErrorCode = U_ZERO_ERROR;
    let u8str = intl_convert_utf16_to_utf8(
        zstr_val((*utf16_zval).value.str_0) as *const u16,
        (zstr_len((*utf16_zval).value.str_0) / 2) as i32,
        &raw mut status,
    );
    if php_zend_type_core::ptr_is_absent(u8str.is_null()) {
        zend_error(
            E_WARNING,
            b"Error converting utf16 to utf8 in collator_convert_zval_utf16_to_utf8()\0"
                .as_ptr() as *const ::core::ffi::c_char,
        );
        retval_empty_string(rv);
    } else {
        (*rv).value.str_0 = u8str;
        (*rv).u1 = IS_STRING_EX;
        (*rv).u2 = 0;
    }
    rv
    }
}

pub fn collator_convert_zstr_utf8_to_utf16(
    utf8_str: *mut zend_string,
) -> *mut zend_string {
    {
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut zstr = intl_convert_utf8_to_utf16_zstr(zstr_val(utf8_str), zstr_len(utf8_str), &raw mut status);
    if php_zend_type_core::value_is_positive(status) {
        php_zend_helpers::c_zend_error0(
            E_WARNING,
            b"Error casting object to string in collator_convert_zstr_utf8_to_utf16()\0"
                .as_ptr() as *const ::core::ffi::c_char,
        );
        zstr = zend_string_init(b"\0".as_ptr() as *const ::core::ffi::c_char, 0, false);
    }
    zstr
    }
}

pub fn collator_convert_object_to_string(
    obj: *mut zval,
    rv: *mut zval,
) -> *mut zval {
    unsafe {
    if (*obj).u1 & 0xff != IS_OBJECT {
        z_try_addref(obj);
        return obj;
    }
    let zo = (*obj).value.ptr;
    let handlers = *((zo as *const u8).add(24) as *const *const u8);
    // cast_object at handlers offset 144
    let cast_object: php_zend_layout::OptRustFn3<*mut ::core::ffi::c_void, *mut zval, i32, i32> = ::core::mem::transmute(*(handlers.add(144) as *const usize));
    let zstr = rv;
    let cast_failed = match cast_object {
        Some(f) => f(zo, zstr, IS_STRING as i32) == FAILURE,
        None => true,
    };
    if cast_failed {
        zval_ptr_dtor(zstr);
        z_try_addref(obj);
        return obj;
    }
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut converted_str = intl_convert_utf8_to_utf16_zstr(
        zstr_val((*zstr).value.str_0),
        zstr_len((*zstr).value.str_0),
        &raw mut status,
    );
    if php_zend_type_core::value_is_positive(status) {
        zend_error(
            E_WARNING,
            b"Error casting object to string in collator_convert_object_to_string()\0"
                .as_ptr() as *const ::core::ffi::c_char,
        );
        converted_str = zend_string_init(b"\0".as_ptr() as *const ::core::ffi::c_char, 0, false);
    }
    // zval_ptr_dtor_str(zstr)
    if (*zstr).u1 & 0xff == IS_STRING {
        zend_string_release_ex((*zstr).value.str_0, false);
    }
    retval_str(zstr, converted_str);
    zstr
    }
}

pub fn collator_convert_string_to_number_if_possible(
    str_: *mut zval,
    rv: *mut zval,
) -> *mut zval {
    unsafe {
    let mut lval: i64 = 0;
    let mut dval: f64 = 0.0;
    if (*str_).u1 & 0xff != IS_STRING {
        z_try_addref(str_);
        return str_;
    }
    let is_numeric = collator_is_numeric(
        zstr_val((*str_).value.str_0) as *mut u16,
        (zstr_len((*str_).value.str_0) / 2) as i32,
        &raw mut lval,
        &raw mut dval,
        false,
    );
    if php_zend_type_core::value_is_nonzero(is_numeric) {
        if is_numeric == IS_LONG as u8 {
            *rv = zval_long(lval);
        }
        if is_numeric == IS_DOUBLE_TYPE {
            *rv = zval_double(dval);
        }
    } else {
        z_try_addref(str_);
        return str_;
    }
    rv
    }
}

pub fn collator_convert_string_to_number(
    str_: *mut zval,
    rv: *mut zval,
) -> *mut zval {
    unsafe {
    let mut num = collator_convert_string_to_number_if_possible(str_, rv);
    if num == str_ {
        zval_ptr_dtor(num);
        num = rv;
        *num = zval_long(0);
    }
    num
    }
}

pub fn collator_convert_string_to_double(
    str_: *mut zval,
    rv: *mut zval,
) -> *mut zval {
    unsafe {
    let num = collator_convert_string_to_number(str_, rv);
    if (*num).u1 & 0xff == IS_LONG {
        *num = zval_double((*num).value.lval as f64);
    }
    num
    }
}

pub fn collator_zval_to_string(arg: *mut zval) -> *mut zend_string {
    unsafe {
    if (*arg).u1 & 0xff == IS_STRING {
        return zstr_copy((*arg).value.str_0);
    }
    let utf8_str = zval_get_string(arg);
    let utf16_str = collator_convert_zstr_utf8_to_utf16(utf8_str);
    zend_string_release_ex(utf8_str, false);
    utf16_str
    }
}

pub fn collator_normalize_sort_argument(
    arg: *mut zval,
    rv: *mut zval,
) -> *mut zval {
    unsafe {
    if (*arg).u1 & 0xff != IS_STRING {
        z_try_addref(arg);
        return arg;
    }
    let mut n_arg = collator_convert_string_to_number_if_possible(arg, rv);
    if n_arg == arg {
        zval_ptr_dtor(n_arg);
        n_arg = collator_convert_zstr_utf16_to_utf8(arg, rv);
    }
    n_arg
    }
}

// ---- collator_sort.c ----

extern "C" fn collator_regular_compare_function(
    result: *mut zval,
    op1: *mut zval,
    op2: *mut zval,
) -> i32 {
    unsafe {
    let mut rc = SUCCESS;
    let mut str1 = zval { value: zend_value { lval: 0 }, u1: IS_NULL, u2: 0 };
    let mut str2 = zval { value: zend_value { lval: 0 }, u1: IS_NULL, u2: 0 };
    let mut num1 = zval { value: zend_value { lval: 0 }, u1: IS_NULL, u2: 0 };
    let mut num2 = zval { value: zend_value { lval: 0 }, u1: IS_NULL, u2: 0 };
    let mut norm1 = zval { value: zend_value { lval: 0 }, u1: IS_NULL, u2: 0 };
    let mut norm2 = zval { value: zend_value { lval: 0 }, u1: IS_NULL, u2: 0 };
    let mut num1_p: *mut zval = ::core::ptr::null_mut();
    let mut num2_p: *mut zval = ::core::ptr::null_mut();
    let str1_p = collator_convert_object_to_string(op1, &raw mut str1);
    let str2_p = collator_convert_object_to_string(op2, &raw mut str2);
    let icu_compare = (*str1_p).u1 & 0xff == IS_STRING
        && (*str2_p).u1 & 0xff == IS_STRING
        && {
            num1_p = collator_convert_string_to_number_if_possible(str1_p, &raw mut num1);
            if str1_p == num1_p {
                true
            } else {
                num2_p = collator_convert_string_to_number_if_possible(str2_p, &raw mut num2);
                str2_p == num2_p
            }
        };
    if icu_compare {
        let s1 = (*str1_p).value.str_0;
        let s2 = (*str2_p).value.str_0;
        *result = zval_long(ucol_strcoll(
            globals_current_collator(),
            zstr_val(s1) as *const u16,
            (zstr_len(s1) / 2) as i32,
            zstr_val(s2) as *const u16,
            (zstr_len(s2) / 2) as i32,
        ) as i64);
    } else {
        let norm1_p: *mut zval;
        let norm2_p: *mut zval;
        if php_zend_type_core::ptr_is_present(num1_p.is_null()) {
            if num1_p == str1_p {
                norm1_p = collator_convert_zstr_utf16_to_utf8(str1_p, &raw mut norm1);
                norm2_p = collator_normalize_sort_argument(str2_p, &raw mut norm2);
            } else {
                z_try_addref(num1_p);
                norm1_p = num1_p;
                z_try_addref(num2_p);
                norm2_p = num2_p;
            }
        } else {
            norm1_p = collator_normalize_sort_argument(str1_p, &raw mut norm1);
            norm2_p = collator_normalize_sort_argument(str2_p, &raw mut norm2);
        }
        rc = compare_function(result, norm1_p, norm2_p);
        zval_ptr_dtor(norm1_p);
        zval_ptr_dtor(norm2_p);
    }
    if php_zend_type_core::ptr_is_present(num1_p.is_null()) {
        zval_ptr_dtor(num1_p);
    }
    if php_zend_type_core::ptr_is_present(num2_p.is_null()) {
        zval_ptr_dtor(num2_p);
    }
    zval_ptr_dtor(str1_p);
    zval_ptr_dtor(str2_p);
    rc
    }
}

extern "C" fn collator_numeric_compare_function(
    result: *mut zval,
    op1: *mut zval,
    op2: *mut zval,
) -> i32 {
    unsafe {
    let mut num1 = zval { value: zend_value { lval: 0 }, u1: IS_NULL, u2: 0 };
    let mut num2 = zval { value: zend_value { lval: 0 }, u1: IS_NULL, u2: 0 };
    let mut num1_p: *mut zval = ::core::ptr::null_mut();
    let mut num2_p: *mut zval = ::core::ptr::null_mut();
    let mut op1 = op1;
    let mut op2 = op2;
    if (*op1).u1 & 0xff == IS_STRING {
        num1_p = collator_convert_string_to_double(op1, &raw mut num1);
        op1 = num1_p;
    }
    if (*op2).u1 & 0xff == IS_STRING {
        num2_p = collator_convert_string_to_double(op2, &raw mut num2);
        op2 = num2_p;
    }
    *result = zval_long(numeric_compare_function(op1, op2) as i64);
    if php_zend_type_core::ptr_is_present(num1_p.is_null()) {
        zval_ptr_dtor(num1_p);
    }
    if php_zend_type_core::ptr_is_present(num2_p.is_null()) {
        zval_ptr_dtor(num2_p);
    }
    SUCCESS
    }
}

extern "C" fn collator_icu_compare_function(
    result: *mut zval,
    op1: *mut zval,
    op2: *mut zval,
) -> i32 {
    unsafe {
    let str1 = collator_zval_to_string(op1);
    let str2 = collator_zval_to_string(op2);
    *result = zval_long(ucol_strcoll(
        globals_current_collator(),
        zstr_val(str1) as *const u16,
        (zstr_len(str1) / 2) as i32,
        zstr_val(str2) as *const u16,
        (zstr_len(str2) / 2) as i32,
    ) as i64);
    zend_string_release_ex(str1, false);
    zend_string_release_ex(str2, false);
    SUCCESS
    }
}

/// bucket_compare_func_t: Bucket val at offset 0.
fn collator_compare_func(f: *mut zval, s: *mut zval) -> i32 {
    unsafe {
    let mut result = zval { value: zend_value { lval: 0 }, u1: IS_NULL, u2: 0 };
    if globals_compare_func()(&raw mut result, f, s) == FAILURE {
        return 0;
    }
    if result.u1 & 0xff == IS_DOUBLE_TYPE as u32 {
        let d = f64::from_bits(result.value.lval as u64);
        if d < 0.0 {
            return -1;
        } else if d > 0.0 {
            return 1;
        } else {
            return 0;
        }
    }
    convert_to_long(&raw mut result);
    if php_zend_type_core::value_is_negative(result.value.lval) {
        -1
    } else if php_zend_type_core::value_is_positive(result.value.lval) {
        1
    } else {
        0
    }
    }
}

fn collator_get_compare_function(sort_flags: i64) -> CompareFunc {
    match sort_flags {
        COLLATOR_SORT_NUMERIC => collator_numeric_compare_function,
        COLLATOR_SORT_STRING => collator_icu_compare_function,
        _ => collator_regular_compare_function,
    }
}

fn collator_sort_internal(
    renumber: bool,
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut array: *mut zval = ::core::ptr::null_mut();
    let mut sort_flags: i64 = COLLATOR_SORT_REGULAR;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Oa|l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Collator_ce_ptr.get(),
        &raw mut array,
        &raw mut sort_flags,
    ) == FAILURE
    {
        return;
    }
    let co = fetch_and_reset(object);
    if php_zend_type_core::ptr_is_absent((*co).handle.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Object not initialized\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    set_globals_compare_func(collator_get_compare_function(sort_flags));
    let hash = (*array).value.arr;
    let sorted = zend_array_dup(hash);
    collator_convert_hash_from_utf8_to_utf16(sorted, err_code_ptr(&mut *(co)));
    if err_code(co) > 0 {
        zend_array_destroy(sorted);
    }
    if collator_check_status(
        co,
        b"Error converting hash from UTF-8 to UTF-16\0",
        return_value,
    ) {
        return;
    }
    let saved_collator = globals_current_collator();
    set_globals_current_collator((*co).handle as *mut UCollator);
    // zend_hash_sort(sorted, collator_compare_func, renumber)
    zend_hash_sort_ex(
        sorted,
        zend_sort as *mut ::core::ffi::c_void,
        collator_compare_func as *mut ::core::ffi::c_void,
        renumber,
    );
    set_globals_current_collator(saved_collator);
    collator_convert_hash_from_utf16_to_utf8(sorted, err_code_ptr(&mut *(co)));
    if err_code(co) > 0 {
        zend_array_destroy(sorted);
    }
    if collator_check_status(
        co,
        b"Error converting hash from UTF-16 to UTF-8\0",
        return_value,
    ) {
        return;
    }
    let mut garbage = *array;
    (*array).value.arr = sorted;
    (*array).u1 = IS_ARRAY_EX;
    zval_ptr_dtor(&raw mut garbage);
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_collator_sort(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    collator_sort_internal(true, execute_data, return_value);
    }
pub fn zif_collator_asort(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    collator_sort_internal(false, execute_data, return_value);
    }

#[repr(C)]
struct CollatorSortKeyIndex {
    key: *mut ::core::ffi::c_char,
    zstr: *mut zval,
}
fn collator_cmp_sort_keys(
    p1: *const ::core::ffi::c_void,
    p2: *const ::core::ffi::c_void,
) -> i32 {
    {
    let key1 = php_zend_helpers::ptr_mut_c((p1 as *const CollatorSortKeyIndex)).key;
    let key2 = php_zend_helpers::ptr_mut_c((p2 as *const CollatorSortKeyIndex)).key;
    libc_strcmp(key1, key2)
    }
}
fn collator_sortkey_swap(
    p: *mut CollatorSortKeyIndex,
    q: *mut CollatorSortKeyIndex,
) {
    unsafe {
    let t = ::core::ptr::read(p);
    ::core::ptr::write(p, ::core::ptr::read(q));
    ::core::ptr::write(q, t);
    }
}
#[no_mangle]

pub fn zif_collator_sort_with_sort_keys(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    const DEF_SORT_KEYS_BUF_SIZE: u32 = 1048576;
    const DEF_SORT_KEYS_BUF_INCREMENT: u32 = 1048576;
    const DEF_SORT_KEYS_INDX_BUF_SIZE: u32 = 1048576;
    const DEF_SORT_KEYS_INDX_BUF_INCREMENT: u32 = 1048576;
    const DEF_UTF16_BUF_SIZE: i32 = 1024;
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut array: *mut zval = ::core::ptr::null_mut();
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Oa\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Collator_ce_ptr.get(),
        &raw mut array,
    ) == FAILURE
    {
        return;
    }
    let co = fetch_and_reset(object);
    if collator_check_initialized(co) == FAILURE {
        return;
    }
    let hash = (*array).value.arr;
    if php_zend_type_core::ptr_is_absent(hash.is_null()) || zend_hash_num_elements(&*(hash)) == 0 {
        retval_bool(&mut *(return_value), true);
        return;
    }
    let mut sort_key_buf = _ecalloc(DEF_SORT_KEYS_BUF_SIZE as usize, 1) as *mut u8;
    let mut sort_key_buf_size: u32 = DEF_SORT_KEYS_BUF_SIZE;
    let mut sort_key_buf_offset: isize = 0;
    let mut sort_key_indx_buf =
        _ecalloc(DEF_SORT_KEYS_INDX_BUF_SIZE as usize, 1) as *mut CollatorSortKeyIndex;
    let mut sort_key_indx_buf_size: u32 = DEF_SORT_KEYS_INDX_BUF_SIZE;
    let sort_key_indx_size: u32 = ::core::mem::size_of::<CollatorSortKeyIndex>() as u32;
    let mut sort_key_count: u32 = 0;
    let mut utf16_buf = _safe_emalloc(DEF_UTF16_BUF_SIZE as usize, 2, 0) as *mut u16;
    let mut utf16_buf_size: i32 = DEF_UTF16_BUF_SIZE;
    let mut failed = false;
    hash_foreach_val(hash, |hash_data| {
        if failed {
            return;
        }
        let mut utf16_len: i32 = utf16_buf_size;
        if (*hash_data).u1 & 0xff == IS_STRING {
            intl_convert_utf8_to_utf16(
                &raw mut utf16_buf,
                &raw mut utf16_len,
                zstr_val((*hash_data).value.str_0),
                zstr_len((*hash_data).value.str_0),
                err_code_ptr(&mut *(co)),
            );
            if err_code(co) > 0 {
                intl_error_set_code(::core::ptr::null_mut(), err_code(co));
                intl_errors_set_custom_msg(
                    err_ptr(&mut *(co)),
                    b"Sort with sort keys failed\0".as_ptr() as *const ::core::ffi::c_char,
                );
                failed = true;
                return;
            }
        } else {
            utf16_len = 0;
            *utf16_buf = 0;
        }
        if utf16_len + 1 > utf16_buf_size {
            utf16_buf_size = utf16_len + 1;
        }
        let mut buf_left: u32 = (sort_key_buf_size as isize - sort_key_buf_offset) as u32;
        let mut sort_key_len: u32 = ucol_getSortKey(
            (*co).handle as *const UCollator,
            utf16_buf,
            utf16_len,
            sort_key_buf.offset(sort_key_buf_offset),
            buf_left as i32,
        ) as u32;
        if sort_key_len > buf_left {
            let buf_increment = if sort_key_len > DEF_SORT_KEYS_BUF_INCREMENT {
                sort_key_len
            } else {
                DEF_SORT_KEYS_BUF_INCREMENT
            };
            sort_key_buf_size += buf_increment;
            buf_left += buf_increment;
            sort_key_buf =
                _erealloc(sort_key_buf as *mut ::core::ffi::c_void, sort_key_buf_size as usize)
                    as *mut u8;
            sort_key_len = ucol_getSortKey(
                (*co).handle as *const UCollator,
                utf16_buf,
                utf16_len,
                sort_key_buf.offset(sort_key_buf_offset),
                buf_left as i32,
            ) as u32;
        }
        if (sort_key_count + 1) * sort_key_indx_size > sort_key_indx_buf_size {
            let buf_increment = if sort_key_indx_size > DEF_SORT_KEYS_INDX_BUF_INCREMENT {
                sort_key_indx_size
            } else {
                DEF_SORT_KEYS_INDX_BUF_INCREMENT
            };
            sort_key_indx_buf_size += buf_increment;
            sort_key_indx_buf = _erealloc(
                sort_key_indx_buf as *mut ::core::ffi::c_void,
                sort_key_indx_buf_size as usize,
            ) as *mut CollatorSortKeyIndex;
        }
        (*sort_key_indx_buf.add(sort_key_count as usize)).key =
            sort_key_buf_offset as *mut ::core::ffi::c_char;
        (*sort_key_indx_buf.add(sort_key_count as usize)).zstr = hash_data;
        sort_key_buf_offset += sort_key_len as isize;
        sort_key_count += 1;
    });
    if failed {
        if php_zend_type_core::ptr_is_present(utf16_buf.is_null()) {
            _efree(utf16_buf as *mut ::core::ffi::c_void);
        }
        _efree(sort_key_indx_buf as *mut ::core::ffi::c_void);
        _efree(sort_key_buf as *mut ::core::ffi::c_void);
        retval_bool(&mut *(return_value), false);
        return;
    }
    for j in 0..sort_key_count {
        let idx = sort_key_indx_buf.add(j as usize);
        (*idx).key = sort_key_buf.offset((*idx).key as isize) as *mut ::core::ffi::c_char;
    }
    zend_sort(
        sort_key_indx_buf as *mut ::core::ffi::c_void,
        sort_key_count as usize,
        sort_key_indx_size as usize,
        collator_cmp_sort_keys as *mut ::core::ffi::c_void,
        collator_sortkey_swap as *mut ::core::ffi::c_void,
    );
    let mut garbage = *array;
    array_init_size(array, sort_key_count);
    zend_hash_real_init_packed((*array).value.arr);
    for j in 0..sort_key_count {
        let zstr = (*sort_key_indx_buf.add(j as usize)).zstr;
        z_try_addref(zstr);
        zend_hash_next_index_insert((*array).value.arr, zstr);
    }
    if php_zend_type_core::ptr_is_present(utf16_buf.is_null()) {
        _efree(utf16_buf as *mut ::core::ffi::c_void);
    }
    zval_ptr_dtor(&raw mut garbage);
    _efree(sort_key_indx_buf as *mut ::core::ffi::c_void);
    _efree(sort_key_buf as *mut ::core::ffi::c_void);
    retval_bool(&mut *(return_value), true);
    }
}
#[no_mangle]

pub fn zif_collator_get_sort_key(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut object: *mut zval = ::core::ptr::null_mut();
    let mut str_: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut str_len: usize = 0;
    let mut ustr: *mut u16 = ::core::ptr::null_mut();
    let mut ustr_len: i32 = 0;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"Os\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut object,
        Collator_ce_ptr.get(),
        &raw mut str_,
        &raw mut str_len,
    ) == FAILURE
    {
        return;
    }
    let co = fetch_and_reset(object);
    if collator_check_initialized(co) == FAILURE {
        return;
    }
    intl_convert_utf8_to_utf16(
        &raw mut ustr,
        &raw mut ustr_len,
        str_,
        str_len,
        err_code_ptr(&mut *(co)),
    );
    if err_code(co) > 0 {
        intl_error_set_code(::core::ptr::null_mut(), err_code(co));
        intl_errors_set_custom_msg(
            err_ptr(&mut *(co)),
            b"Error converting first argument to UTF-16\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        _efree(ustr as *mut ::core::ffi::c_void);
        retval_bool(&mut *(return_value), false);
        return;
    }
    let mut key_len = ucol_getSortKey(
        (*co).handle as *const UCollator,
        ustr,
        ustr_len,
        ::core::ptr::null_mut(),
        0,
    );
    if php_zend_type_core::value_is_zero(key_len) {
        _efree(ustr as *mut ::core::ffi::c_void);
        retval_bool(&mut *(return_value), false);
        return;
    }
    let key_str = zend_string_alloc(key_len as usize, false);
    key_len = ucol_getSortKey(
        (*co).handle as *const UCollator,
        ustr,
        ustr_len,
        zstr_val(key_str) as *mut u8,
        key_len,
    );
    _efree(ustr as *mut ::core::ffi::c_void);
    if php_zend_type_core::value_is_zero(key_len) {
        zend_string_efree(key_str);
        retval_bool(&mut *(return_value), false);
        return;
    }
    zstr_set_len(key_str, (key_len - 1) as usize);
    *zstr_val(key_str).add((key_len - 1) as usize) = 0;
    retval_str(return_value, key_str);
    }
}

/// collator_object_destroy() (collator_class.c)
pub fn collator_object_destroy(co: *mut intl_object_layout) {
    unsafe {
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    if php_zend_type_core::ptr_is_present((*co).handle.is_null()) {
        ucol_close((*co).handle as *mut UCollator);
        (*co).handle = ::core::ptr::null_mut();
    }
    intl_error_reset(err_ptr(&mut *(co)) as *mut intl_error);
    }
}
/// collator_object_init() (collator_class.c)
pub fn collator_object_init(co: *mut intl_object_layout) {
    unsafe {
    if php_zend_type_core::ptr_is_absent(co.is_null()) {
        return;
    }
    intl_error_init(err_ptr(&mut *(co)));
    }
}
