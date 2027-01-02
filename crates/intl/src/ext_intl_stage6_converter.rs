// Round 523 stage 6: UConverter hand translation of upstream
// converter/converter.c (C, ICU ucnv_* C API). Layout:
// php_converter_object { UConverter *src, *dest;
// zend_fcall_info_cache to_cache, from_cache; intl_error
// error; uint32_t convert_depth; zend_object obj; }
// zo@120, size 176. ICU callbacks are only installed for
// subclasses (upstream short-circuits the base class) and
// dispatch through the resolved toUCallback/fromUCallback
// method caches, exactly like zend_call_known_fcc upstream.

use php_zend_helpers::OffsetFromExt as _;
use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;
use crate::ext_intl_stage4_common::*;
use crate::ext_intl_stage5_common::*;
use crate::ext_intl_stage6_arginfo::*;
use crate::ext_intl_stage6_common::*;
use crate::ext_intl_stage6_consts::UCONVERTER_CONSTS;

#[repr(C)]
struct converter_layout {
    src: *mut UConverter,
    dest: *mut UConverter,
    to_cache: zend_fcall_info_cache,
    from_cache: zend_fcall_info_cache,
    error: intl_error_layout,
    convert_depth: u32,
    _pad: u32,
    zo: [u8; 56],
}
const CONV_ZO_OFFSET: usize = 120;
const CONV_OBJECT_SIZE: usize = 176;

static UConverter_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());
static CONV_HANDLERS: php_zend_helpers::SyncCell<zend_object_handlers> = php_zend_helpers::SyncCell::new(handlers_box());

fn conv_from_zo(zo: *mut ::core::ffi::c_void) -> *mut converter_layout {
    (zo as *mut u8).wrapping_sub(CONV_ZO_OFFSET) as *mut converter_layout
}
fn conv_fetch(object: *mut zval) -> *mut converter_layout {
    conv_from_zo(obj_of_zval(object))
    }
fn conv_err(obj: *mut converter_layout) -> *mut intl_error_layout {
    if php_zend_type_core::ptr_is_absent(obj.is_null()) {
        ::core::ptr::null_mut()
    } else {
        &raw mut php_zend_helpers::ptr_mut(obj).error
    }
    }

/// php_converter_throw_failure
fn throw_failure(obj: *mut converter_layout, error: UErrorCode, msg: &[u8]) {
    {
    let c = cstring(msg);
    intl_errors_set(conv_err(obj), error, c.as_ptr() as *const ::core::ffi::c_char);
    }
}
/// THROW_UFAILURE
fn throw_ufailure(obj: *mut converter_layout, error: UErrorCode) {
    unsafe {
    let name = u_errorName(error);
    let name = if php_zend_type_core::ptr_is_absent(name.is_null()) {
        b"".to_vec()
    } else {
        bytes_of(name, libc_strlen(name))
    };
    let mut msg = format!("returned error {}: ", error).into_bytes();
    msg.extend_from_slice(&name);
    throw_failure(obj, error, &msg);
    }
}

/// php_converter_default_callback
fn default_callback(
    return_value: *mut zval,
    zobj: *mut zval,
    reason: i64,
    error: *mut zval,
) {
    unsafe {
    // UCNV_UNASSIGNED 0, UCNV_ILLEGAL 1, UCNV_IRREGULAR 2
    if php_zend_type_core::value_is_nonzero(reason) && php_zend_type_core::value_is_not_one(reason) && reason != 2 {
        return;
    }
    let objval = conv_fetch(zobj);
    let mut chars = [0u8; 127];
    let mut chars_len: i8 = 127;
    let mut uerror: UErrorCode = U_ZERO_ERROR;
    if php_zend_type_core::ptr_is_absent((*objval).src.is_null()) {
        throw_failure(
            objval,
            U_INVALID_STATE_ERROR,
            b"Source Converter has not been initialized yet",
        );
        chars[0] = 0x1A;
        chars[1] = 0;
        chars_len = 1;
        try_assign_ref_long(error, U_INVALID_STATE_ERROR as i64);
        retval_stringl(
            return_value,
            chars.as_ptr() as *const ::core::ffi::c_char,
            chars_len as usize,
        );
        return;
    }
    ucnv_getSubstChars(
        (*objval).src,
        chars.as_mut_ptr() as *mut ::core::ffi::c_char,
        &raw mut chars_len,
        &raw mut uerror,
    );
    if php_zend_type_core::value_is_positive(uerror) {
        throw_ufailure(objval, uerror);
        chars[0] = 0x1A;
        chars[1] = 0;
        chars_len = 1;
    }
    try_assign_ref_long(error, uerror as i64);
    retval_stringl(
        return_value,
        chars.as_ptr() as *const ::core::ffi::c_char,
        chars_len as usize,
    );
    }
}

pub fn zim_UConverter_toUCallback(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    {
    let mut reason: i64 = 0;
    let mut source: *mut zend_string = ::core::ptr::null_mut();
    let mut code_units: *mut zend_string = ::core::ptr::null_mut();
    let mut error: *mut zval = ::core::ptr::null_mut();
    if php_zend_helpers::c_zend_parse_parameters4(
        num_args(execute_data),
        b"lSSz\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut reason,
        &raw mut source,
        &raw mut code_units,
        &raw mut error,
    ) == FAILURE
    {
        return;
    }
    default_callback(return_value, this_ptr(execute_data), reason, error);
    }
}
pub fn zim_UConverter_fromUCallback(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    {
    let mut reason: i64 = 0;
    let mut source: *mut zval = ::core::ptr::null_mut();
    let mut code_point: i64 = 0;
    let mut error: *mut zval = ::core::ptr::null_mut();
    if php_zend_helpers::c_zend_parse_parameters4(
        num_args(execute_data),
        b"lalz\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut reason,
        &raw mut source,
        &raw mut code_point,
        &raw mut error,
    ) == FAILURE
    {
        return;
    }
    default_callback(return_value, this_ptr(execute_data), reason, error);
    }
}

/// php_converter_check_limits
fn check_limits(obj: *mut converter_layout, available: i64, needed: i64) -> bool {
    if available < needed {
        let msg = format!(
            "Buffer overrun {} bytes needed, {} available",
            needed, available
        );
        throw_failure(obj, U_BUFFER_OVERFLOW_ERROR, msg.as_bytes());
        return false;
    }
    true
    }

/// U8_NEXT equivalent: decode one codepoint (ICU semantics:
/// invalid sequences yield the negative error codepoint).
fn u8_next(s: &[u8], i: &mut usize) -> i32 {
    let len = s.len();
    let start = *i;
    if start >= len {
        return -1;
    }
    let c = s[start];
    if c < 0x80 {
        *i += 1;
        return c as i32;
    }
    // ICU U8_NEXT_FFFD-style table behavior via u8_nextCharSafeBody
    // is complex; use the standard ICU macro logic:
    let (mut cp, need): (i32, usize) = if c >= 0xC2 && c <= 0xDF {
        ((c & 0x1F) as i32, 1)
    } else if c >= 0xE0 && c <= 0xEF {
        ((c & 0x0F) as i32, 2)
    } else if c >= 0xF0 && c <= 0xF4 {
        ((c & 0x07) as i32, 3)
    } else {
        *i += 1;
        return -(c as i32) - 1; // not reached for valid callback strings
    };
    if start + need >= len + 1 || start + need > len - 1 {
        // truncated
        *i = len;
        return -1;
    }
    for k in 1..=need {
        let t = s[start + k];
        if t & 0xC0 != 0x80 {
            *i = start + k;
            return -1;
        }
        cp = (cp << 6) | (t & 0x3F) as i32;
    }
    *i = start + need + 1;
    cp
}

/// php_converter_append_toUnicode_target
fn append_to_unicode_target(
    val: *mut zval,
    args: *mut UConverterToUnicodeArgs,
    objval: *mut converter_layout,
) {
    unsafe {
    let val = zval_deref(val);
    match (*val).u1 & 0xff {
        IS_NULL => {}
        IS_LONG => {
            let lval = (*val).value.lval;
            if php_zend_type_core::value_is_negative(lval) || lval > 0x10FFFF {
                let msg = format!("Invalid codepoint U+{:04x}", lval);
                throw_failure(objval, U_ILLEGAL_ARGUMENT_ERROR, msg.as_bytes());
                return;
            }
            if lval > 0xFFFF {
                if check_limits(
                    objval,
                    (*args).target_limit.c_offset_from((*args).target) as i64,
                    2,
                ) {
                    *(*args).target = (((lval - 0x10000) >> 10) | 0xD800) as u16;
                    (*args).target = (*args).target.add(1);
                    *(*args).target = (((lval - 0x10000) & 0x3FF) | 0xDC00) as u16;
                    (*args).target = (*args).target.add(1);
                }
                return;
            }
            if check_limits(
                objval,
                (*args).target_limit.c_offset_from((*args).target) as i64,
                1,
            ) {
                *(*args).target = lval as u16;
                (*args).target = (*args).target.add(1);
            }
        }
        IS_STRING => {
            let bytes = zstr_bytes((*val).value.str_0);
            let mut i = 0usize;
            while i != bytes.len()
                && check_limits(
                    objval,
                    (*args).target_limit.c_offset_from((*args).target) as i64,
                    1,
                )
            {
                let c = u8_next(&bytes, &mut i);
                *(*args).target = c as u16;
                (*args).target = (*args).target.add(1);
            }
        }
        IS_ARRAY => {
            let ht = (*val).value.arr;
            hash_foreach_val(ht, |tmp| {
                append_to_unicode_target(tmp, args, objval);
            });
        }
        _ => {
            throw_failure(
                objval,
                U_ILLEGAL_ARGUMENT_ERROR,
                b"toUCallback() specified illegal type for substitution character",
            );
        }
    }
    }
}

/// ZVAL_MAKE_REF on a long zval: allocate zend_reference.
/// zend_reference { gc(8); zval val; HashTable *sources; }
/// size 32. IS_REFERENCE_EX = IS_REFERENCE|refcounted|collectable.
fn make_ref_long(zv: *mut zval) {
    unsafe {
    let ref_ = _emalloc(32) as *mut u8;
    *(ref_ as *mut u32) = 1; // gc.refcount
    *((ref_.add(4)) as *mut u32) = IS_REFERENCE | (2 << 4); // GC_REFERENCE|NOT_COLLECTABLE? measured below
    *((ref_.add(8)) as *mut zval) = *zv;
    *((ref_.add(24)) as *mut *mut ::core::ffi::c_void) = ::core::ptr::null_mut();
    (*zv).value.ptr = ref_ as *mut ::core::ffi::c_void;
    (*zv).u1 = IS_REFERENCE | (1 << 8) | (2 << 8);
    (*zv).u2 = 0;
    }
}

fn call_callback(
    cache: *mut zend_fcall_info_cache,
    retval: *mut zval,
    zargs: *mut zval,
) {
    {
    // zend_call_known_fcc inline -> zend_call_known_function
    zend_call_known_function(
        php_zend_helpers::ptr_mut_c(cache).function_handler,
        php_zend_helpers::ptr_mut_c(cache).object,
        php_zend_helpers::ptr_mut_c(cache).called_scope,
        retval,
        4,
        zargs,
        ::core::ptr::null_mut(),
    );
    }
}
fn read_error_arg(zargs: *mut zval, p_error: *mut UErrorCode) {
    unsafe {
    let a3 = zargs.add(3);
    if (*a3).u1 & 0xff == IS_LONG {
        *p_error = (*a3).value.lval as UErrorCode;
    } else if (*a3).u1 & 0xff == IS_REFERENCE {
        let inner = zval_deref(a3);
        if (*inner).u1 & 0xff == IS_LONG {
            *p_error = (*inner).value.lval as UErrorCode;
        }
    }
    }
}

/// php_converter_to_u_callback (ICU callback)
fn to_u_callback(
    context: *const ::core::ffi::c_void,
    args: *mut UConverterToUnicodeArgs,
    code_units: *const ::core::ffi::c_char,
    length: i32,
    reason: i32,
    p_error_code: *mut UErrorCode,
) {
    unsafe {
    let objval = context as *mut converter_layout;
    let mut retval = zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    };
    let mut zargs = [zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    }; 4];
    retval_long(&mut zargs[0], reason as i64);
    if php_zend_type_core::ptr_is_present((*args).source.is_null()) {
        let len = (*args).source_limit.c_offset_from((*args).source) as usize;
        retval_stringl(&raw mut zargs[1], (*args).source, len);
    } else {
        retval_empty_string(&raw mut zargs[1]);
    }
    if php_zend_type_core::ptr_is_present(code_units.is_null()) {
        retval_stringl(&raw mut zargs[2], code_units, length as usize);
    } else {
        retval_empty_string(&raw mut zargs[2]);
    }
    retval_long(&mut zargs[3], *p_error_code as i64);
    make_ref_long(&raw mut zargs[3]);

    call_callback(&raw mut (*objval).to_cache, &raw mut retval, zargs.as_mut_ptr());
    if retval.u1 & 0xff != IS_UNDEF {
        append_to_unicode_target(&raw mut retval, args, objval);
        zval_ptr_dtor(&raw mut retval);
    }
    read_error_arg(zargs.as_mut_ptr(), p_error_code);
    for a in zargs.iter_mut() {
        zval_ptr_dtor(a);
    }
    }
}

/// php_converter_append_fromUnicode_target
fn append_from_unicode_target(
    val: *mut zval,
    args: *mut UConverterFromUnicodeArgs,
    objval: *mut converter_layout,
) {
    unsafe {
    let val = zval_deref(val);
    match (*val).u1 & 0xff {
        IS_NULL => {}
        IS_LONG => {
            if check_limits(
                objval,
                (*args).target_limit.c_offset_from((*args).target) as i64,
                1,
            ) {
                *(*args).target = (*val).value.lval as ::core::ffi::c_char;
                (*args).target = (*args).target.add(1);
            }
        }
        IS_STRING => {
            let bytes = zstr_bytes((*val).value.str_0);
            if check_limits(
                objval,
                (*args).target_limit.c_offset_from((*args).target) as i64,
                bytes.len() as i64,
            ) {
                php_zend_helpers::c_copy_nonoverlapping(
                    bytes.as_ptr(),
                    (*args).target as *mut u8,
                    bytes.len(),
                );
                (*args).target = (*args).target.add(bytes.len());
            }
        }
        IS_ARRAY => {
            let ht = (*val).value.arr;
            hash_foreach_val(ht, |tmp| {
                append_from_unicode_target(tmp, args, objval);
            });
        }
        _ => {
            throw_failure(
                objval,
                U_ILLEGAL_ARGUMENT_ERROR,
                b"fromUCallback() specified illegal type for substitution character",
            );
        }
    }
    }
}

/// php_converter_from_u_callback (ICU callback)
fn from_u_callback(
    context: *const ::core::ffi::c_void,
    args: *mut UConverterFromUnicodeArgs,
    code_units: *const u16,
    length: i32,
    code_point: i32,
    reason: i32,
    p_error_code: *mut UErrorCode,
) {
    unsafe {
    let objval = context as *mut converter_layout;
    let mut retval = zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    };
    let mut zargs = [zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    }; 4];
    retval_long(&mut zargs[0], reason as i64);
    array_init_size(&raw mut zargs[1], length.max(0) as u32);
    zend_hash_real_init_packed(zargs[1].value.arr);
    let mut i = 0i32;
    while i < length {
        // U16_NEXT
        let c1 = *code_units.add(i as usize) as i32;
        i += 1;
        let c = if (0xD800..0xDC00).contains(&c1) && i < length {
            let c2 = *code_units.add(i as usize) as i32;
            if (0xDC00..0xE000).contains(&c2) {
                i += 1;
                ((c1 - 0xD800) << 10) + (c2 - 0xDC00) + 0x10000
            } else {
                c1
            }
        } else {
            c1
        };
        add_next_index_long(&raw mut zargs[1], c as i64);
    }
    retval_long(&mut zargs[2], code_point as i64);
    retval_long(&mut zargs[3], *p_error_code as i64);
    make_ref_long(&raw mut zargs[3]);

    call_callback(
        &raw mut (*objval).from_cache,
        &raw mut retval,
        zargs.as_mut_ptr(),
    );
    if retval.u1 & 0xff != IS_UNDEF {
        append_from_unicode_target(&raw mut retval, args, objval);
        zval_ptr_dtor(&raw mut retval);
    }
    read_error_arg(zargs.as_mut_ptr(), p_error_code);
    for a in zargs.iter_mut() {
        zval_ptr_dtor(a);
    }
    }
}

/// php_converter_set_callbacks
fn set_callbacks(objval: *mut converter_layout, cnv: *mut UConverter) -> bool {
    unsafe {
    let mut ret = true;
    if ce_of_object((objval as *mut u8).add(CONV_ZO_OFFSET) as *mut ::core::ffi::c_void)
        == UConverter_ce_ptr.get()
    {
        return true;
    }
    let mut error: UErrorCode = U_ZERO_ERROR;
    ucnv_setToUCallBack(
        cnv,
        Some(to_u_callback),
        objval as *const ::core::ffi::c_void,
        ::core::ptr::null_mut(),
        ::core::ptr::null_mut(),
        &raw mut error,
    );
    if php_zend_type_core::value_is_positive(error) {
        throw_ufailure(objval, error);
        ret = false;
    }
    error = U_ZERO_ERROR;
    ucnv_setFromUCallBack(
        cnv,
        Some(from_u_callback),
        objval as *const ::core::ffi::c_void,
        ::core::ptr::null_mut(),
        ::core::ptr::null_mut(),
        &raw mut error,
    );
    if php_zend_type_core::value_is_positive(error) {
        throw_ufailure(objval, error);
        ret = false;
    }
    ret
    }
}

/// php_converter_set_encoding; objval may be null (transcode).
fn set_encoding(
    objval: *mut converter_layout,
    pcnv: *mut *mut UConverter,
    enc: *const ::core::ffi::c_char,
) -> bool {
    unsafe {
    let mut error: UErrorCode = U_ZERO_ERROR;
    if php_zend_type_core::ptr_is_present(objval.is_null()) && php_zend_type_core::value_is_positive((*objval).convert_depth) {
        throw_failure(
            objval,
            U_INVALID_STATE_ERROR,
            b"Cannot change encoding while conversion is in progress",
        );
        return false;
    }
    let cnv = ucnv_open(enc, &raw mut error);
    if error == U_AMBIGUOUS_ALIAS_WARNING {
        let mut getname_error: UErrorCode = U_ZERO_ERROR;
        let actual = ucnv_getName(cnv, &raw mut getname_error);
        let actual = if php_zend_type_core::value_is_positive(getname_error) || php_zend_type_core::ptr_is_absent(actual.is_null()) {
            b"(unknown)".to_vec()
        } else {
            bytes_of(actual, libc_strlen(actual))
        };
        let mut msg = b"Ambiguous encoding specified, using ".to_vec();
        msg.extend_from_slice(&actual);
        let c = cstring(&msg);
        intl_error_set(
            ::core::ptr::null_mut(),
            error,
            c.as_ptr() as *const ::core::ffi::c_char,
        );
    } else if php_zend_type_core::value_is_positive(error) {
        if php_zend_type_core::ptr_is_present(objval.is_null()) {
            throw_ufailure(objval, error);
        } else {
            let name = u_errorName(error);
            let name = if php_zend_type_core::ptr_is_absent(name.is_null()) {
                Vec::new()
            } else {
                bytes_of(name, libc_strlen(name))
            };
            let mut msg = format!("Error setting encoding: {} - ", error).into_bytes();
            msg.extend_from_slice(&name);
            let c = cstring(&msg);
            intl_error_set(
                ::core::ptr::null_mut(),
                error,
                c.as_ptr() as *const ::core::ffi::c_char,
            );
        }
        return false;
    }
    if php_zend_type_core::ptr_is_present(objval.is_null()) && !set_callbacks(objval, cnv) {
        return false;
    }
    if php_zend_type_core::ptr_is_present((*pcnv).is_null()) {
        let old = *pcnv;
        *pcnv = cnv;
        ucnv_close(old);
    } else {
        *pcnv = cnv;
    }
    true
    }
}

fn do_set_encoding(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
    is_src: bool,
) {
    unsafe {
    let objval = conv_fetch(this_ptr(execute_data));
    let mut enc: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut enc_len: usize = 0;
    if zend_parse_parameters(
        num_args(execute_data),
        b"s\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut enc,
        &raw mut enc_len,
    ) == FAILURE
    {
        return;
    }
    intl_errors_reset(conv_err(objval));
    let pcnv = if is_src {
        &raw mut (*objval).src
    } else {
        &raw mut (*objval).dest
    };
    retval_bool(&mut *(return_value), set_encoding(objval, pcnv, enc));
    }
}
pub fn zim_UConverter_setSourceEncoding(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    do_set_encoding(execute_data, return_value, true);
    }
pub fn zim_UConverter_setDestinationEncoding(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    do_set_encoding(execute_data, return_value, false);
    }

fn do_get_encoding(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
    is_src: bool,
) {
    unsafe {
    let objval = conv_fetch(this_ptr(execute_data));
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    intl_errors_reset(conv_err(objval));
    let cnv = if is_src { (*objval).src } else { (*objval).dest };
    if php_zend_type_core::ptr_is_absent(cnv.is_null()) {
        retval_null(&mut *(return_value));
        return;
    }
    let name = ucnv_getName(cnv, &raw mut (*objval).error.code);
    if php_zend_type_core::value_is_positive((*objval).error.code) {
        throw_ufailure(objval, (*objval).error.code);
        retval_bool(&mut *(return_value), false);
        return;
    }
    retval_stringl(return_value, name, libc_strlen(name));
    }
}
pub fn zim_UConverter_getSourceEncoding(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    do_get_encoding(execute_data, return_value, true);
    }
pub fn zim_UConverter_getDestinationEncoding(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    do_get_encoding(execute_data, return_value, false);
    }

fn do_get_type(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
    is_src: bool,
) {
    unsafe {
    let objval = conv_fetch(this_ptr(execute_data));
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    intl_errors_reset(conv_err(objval));
    let cnv = if is_src { (*objval).src } else { (*objval).dest };
    if php_zend_type_core::ptr_is_absent(cnv.is_null()) {
        retval_null(&mut *(return_value));
        return;
    }
    let t = ucnv_getType(cnv);
    if php_zend_type_core::value_is_positive((*objval).error.code) {
        throw_ufailure(objval, (*objval).error.code);
        retval_bool(&mut *(return_value), false);
        return;
    }
    retval_long(&mut *(return_value), t as i64);
    }
}
pub fn zim_UConverter_getSourceType(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    do_get_type(execute_data, return_value, true);
    }
pub fn zim_UConverter_getDestinationType(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    do_get_type(execute_data, return_value, false);
    }

pub fn zim_UConverter___construct(
    execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    unsafe {
    let objval = conv_fetch(this_ptr(execute_data));
    let mut src: *mut ::core::ffi::c_char = b"utf-8\0".as_ptr() as *mut ::core::ffi::c_char;
    let mut src_len: usize = 5;
    let mut dest: *mut ::core::ffi::c_char = src;
    let mut dest_len: usize = src_len;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"|s!s!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut dest,
        &raw mut dest_len,
        &raw mut src,
        &raw mut src_len,
    ) == FAILURE
    {
        return;
    }
    if php_zend_type_core::value_is_positive((*objval).convert_depth) {
        throw_failure(
            objval,
            U_INVALID_STATE_ERROR,
            b"Cannot reinitialize converter while conversion is in progress",
        );
        return;
    }
    let old = ctor_exceptions_on();
    if set_encoding(objval, &raw mut (*objval).src, src) {
        let _ = set_encoding(objval, &raw mut (*objval).dest, dest);
    }
    ctor_exceptions_restore(old);
    }
}

pub fn zim_UConverter_setSubstChars(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let objval = conv_fetch(this_ptr(execute_data));
    let mut chars: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut chars_len: usize = 0;
    let mut ret = true;
    if zend_parse_parameters(
        num_args(execute_data),
        b"s\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut chars,
        &raw mut chars_len,
    ) == FAILURE
    {
        return;
    }
    intl_errors_reset(conv_err(objval));
    if php_zend_type_core::ptr_is_present((*objval).src.is_null()) {
        let mut error: UErrorCode = U_ZERO_ERROR;
        ucnv_setSubstChars((*objval).src, chars, chars_len as i8, &raw mut error);
        if php_zend_type_core::value_is_positive(error) {
            throw_ufailure(objval, error);
            ret = false;
        }
    } else {
        throw_failure(
            objval,
            U_INVALID_STATE_ERROR,
            b"Source Converter has not been initialized yet",
        );
        ret = false;
    }
    if php_zend_type_core::ptr_is_present((*objval).dest.is_null()) {
        let mut error: UErrorCode = U_ZERO_ERROR;
        ucnv_setSubstChars((*objval).dest, chars, chars_len as i8, &raw mut error);
        if php_zend_type_core::value_is_positive(error) {
            throw_ufailure(objval, error);
            ret = false;
        }
    } else {
        throw_failure(
            objval,
            U_INVALID_STATE_ERROR,
            b"Destination Converter has not been initialized yet",
        );
        ret = false;
    }
    retval_bool(&mut *(return_value), ret);
    }
}

pub fn zim_UConverter_getSubstChars(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let objval = conv_fetch(this_ptr(execute_data));
    let mut chars = [0u8; 127];
    let mut chars_len: i8 = 127;
    let mut error: UErrorCode = U_ZERO_ERROR;
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    intl_errors_reset(conv_err(objval));
    if php_zend_type_core::ptr_is_absent((*objval).src.is_null()) {
        retval_null(&mut *(return_value));
        return;
    }
    ucnv_getSubstChars(
        (*objval).src,
        chars.as_mut_ptr() as *mut ::core::ffi::c_char,
        &raw mut chars_len,
        &raw mut error,
    );
    if php_zend_type_core::value_is_positive(error) {
        throw_ufailure(objval, error);
        retval_bool(&mut *(return_value), false);
        return;
    }
    retval_stringl(
        return_value,
        chars.as_ptr() as *const ::core::ffi::c_char,
        chars_len as usize,
    );
    }
}

/// php_converter_do_convert; objval may be null (transcode).
fn do_convert(
    dest_cnv: *mut UConverter,
    src_cnv: *mut UConverter,
    src: *const ::core::ffi::c_char,
    src_len: i32,
    objval: *mut converter_layout,
) -> *mut zend_string {
    unsafe {
    let mut error: UErrorCode = U_ZERO_ERROR;
    if php_zend_type_core::ptr_is_absent(src_cnv.is_null()) || php_zend_type_core::ptr_is_absent(dest_cnv.is_null()) {
        throw_failure(
            objval,
            U_INVALID_STATE_ERROR,
            b"Internal converters not initialized",
        );
        return ::core::ptr::null_mut();
    }
    let mut temp_len = 1 + ucnv_toUChars(
        src_cnv,
        ::core::ptr::null_mut(),
        0,
        src,
        src_len,
        &raw mut error,
    );
    if php_zend_type_core::value_is_positive(error) && error != U_BUFFER_OVERFLOW_ERROR {
        throw_ufailure(objval, error);
        return ::core::ptr::null_mut();
    }
    let temp = safe_femalloc(2, temp_len as usize, 2, true) as *mut u16;
    if php_zend_type_core::ptr_is_absent(temp.is_null()) {
        return ::core::ptr::null_mut();
    }
    error = U_ZERO_ERROR;
    temp_len = ucnv_toUChars(src_cnv, temp, temp_len, src, src_len, &raw mut error);
    if php_zend_type_core::value_is_positive(error) {
        throw_ufailure(objval, error);
        _efree(temp as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut();
    }
    *temp.add(temp_len as usize) = 0;
    let ret_len = ucnv_fromUChars(
        dest_cnv,
        ::core::ptr::null_mut(),
        0,
        temp,
        temp_len,
        &raw mut error,
    );
    if php_zend_type_core::value_is_positive(error) && error != U_BUFFER_OVERFLOW_ERROR {
        throw_ufailure(objval, error);
        _efree(temp as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut();
    }
    let ret = zend_string_falloc(ret_len as usize, false, true);
    if php_zend_type_core::ptr_is_absent(ret.is_null()) {
        _efree(temp as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut();
    }
    error = U_ZERO_ERROR;
    let written = ucnv_fromUChars(
        dest_cnv,
        zstr_val(ret),
        ret_len + 1,
        temp,
        temp_len,
        &raw mut error,
    );
    zstr_set_len(ret, written as usize);
    _efree(temp as *mut ::core::ffi::c_void);
    if php_zend_type_core::value_is_positive(error) {
        throw_ufailure(objval, error);
        zend_string_efree(ret);
        return ::core::ptr::null_mut();
    }
    ret
    }
}

pub fn zim_UConverter_reasonText(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut reason: i64 = 0;
    if zend_parse_parameters(
        num_args(execute_data),
        b"l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut reason,
    ) == FAILURE
    {
        return;
    }
    intl_error_reset(::core::ptr::null_mut());
    let text: &[u8] = match reason {
        0 => b"REASON_UNASSIGNED\0",
        1 => b"REASON_ILLEGAL\0",
        2 => b"REASON_IRREGULAR\0",
        3 => b"REASON_RESET\0",
        4 => b"REASON_CLOSE\0",
        5 => b"REASON_CLONE\0",
        _ => {
            zend_argument_value_error(
                1,
                b"must be a UConverter::REASON_* constant\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    };
    retval_stringl(
        return_value,
        text.as_ptr() as *const ::core::ffi::c_char,
        text.len() - 1,
    );
    }
}

pub fn zim_UConverter_convert(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let objval = conv_fetch(this_ptr(execute_data));
    let mut str_: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut str_len: usize = 0;
    let mut reverse: bool = false;
    if zend_parse_parameters(
        num_args(execute_data),
        b"s|b\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut str_,
        &raw mut str_len,
        &raw mut reverse,
    ) == FAILURE
    {
        return;
    }
    intl_errors_reset(conv_err(objval));
    (*objval).convert_depth += 1;
    let ret = do_convert(
        if reverse { (*objval).src } else { (*objval).dest },
        if reverse { (*objval).dest } else { (*objval).src },
        str_,
        str_len as i32,
        objval,
    );
    (*objval).convert_depth -= 1;
    if php_zend_type_core::ptr_is_present(ret.is_null()) {
        retval_str(return_value, ret);
    } else {
        retval_bool(&mut *(return_value), false);
    }
    }
}

pub fn zim_UConverter_transcode(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut str_: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut dest: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut src: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut str_len: usize = 0;
    let mut src_len: usize = 0;
    let mut dest_len: usize = 0;
    let mut options: *mut zval = ::core::ptr::null_mut();
    let mut src_cnv: *mut UConverter = ::core::ptr::null_mut();
    let mut dest_cnv: *mut UConverter = ::core::ptr::null_mut();
    if zend_parse_parameters(
        num_args(execute_data),
        b"sss|a!\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut str_,
        &raw mut str_len,
        &raw mut dest,
        &raw mut dest_len,
        &raw mut src,
        &raw mut src_len,
        &raw mut options,
    ) == FAILURE
    {
        return;
    }
    intl_error_reset(::core::ptr::null_mut());
    if set_encoding(::core::ptr::null_mut(), &raw mut src_cnv, src)
        && set_encoding(::core::ptr::null_mut(), &raw mut dest_cnv, dest)
    {
        let mut error: UErrorCode = U_ZERO_ERROR;
        if php_zend_type_core::ptr_is_present(options.is_null()) && zend_hash_num_elements(&*((*options).value.arr)) != 0 {
            let ht = (*options).value.arr;
            if php_zend_type_core::value_is_nonpositive(error) {
                let tmp = zend_hash_str_find_deref(
                    ht,
                    b"from_subst\0".as_ptr() as *const ::core::ffi::c_char,
                    10,
                );
                if php_zend_type_core::ptr_is_present(tmp.is_null()) && (*tmp).u1 & 0xff == IS_STRING {
                    error = U_ZERO_ERROR;
                    ucnv_setSubstChars(
                        src_cnv,
                        zstr_val((*tmp).value.str_0),
                        (zstr_len((*tmp).value.str_0) & 0x7F) as i8,
                        &raw mut error,
                    );
                }
            }
            if php_zend_type_core::value_is_nonpositive(error) {
                let tmp = zend_hash_str_find_deref(
                    ht,
                    b"to_subst\0".as_ptr() as *const ::core::ffi::c_char,
                    8,
                );
                if php_zend_type_core::ptr_is_present(tmp.is_null()) && (*tmp).u1 & 0xff == IS_STRING {
                    error = U_ZERO_ERROR;
                    ucnv_setSubstChars(
                        dest_cnv,
                        zstr_val((*tmp).value.str_0),
                        (zstr_len((*tmp).value.str_0) & 0x7F) as i8,
                        &raw mut error,
                    );
                }
            }
        }
        if php_zend_type_core::value_is_nonpositive(error) {
            let ret = do_convert(
                dest_cnv,
                src_cnv,
                str_,
                str_len as i32,
                ::core::ptr::null_mut(),
            );
            if php_zend_type_core::ptr_is_present(ret.is_null()) {
                retval_str(return_value, ret);
            }
        }
        if php_zend_type_core::value_is_positive(error) {
            throw_ufailure(::core::ptr::null_mut(), error);
            retval_bool(&mut *(return_value), false);
        }
    } else {
        retval_bool(&mut *(return_value), false);
    }
    if php_zend_type_core::ptr_is_present(src_cnv.is_null()) {
        ucnv_close(src_cnv);
    }
    if php_zend_type_core::ptr_is_present(dest_cnv.is_null()) {
        ucnv_close(dest_cnv);
    }
    }
}

pub fn zim_UConverter_getErrorCode(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let objval = conv_fetch(this_ptr(execute_data));
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    retval_long(&mut *(return_value), intl_error_get_code(conv_err(objval) as *mut intl_error) as i64);
    }
}
pub fn zim_UConverter_getErrorMessage(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let objval = conv_fetch(this_ptr(execute_data));
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let message = intl_error_get_message(conv_err(objval));
    if php_zend_type_core::ptr_is_present(message.is_null()) {
        retval_str(return_value, message);
    } else {
        retval_null(&mut *(return_value));
    }
    }
}

pub fn zim_UConverter_getAvailable(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let count = ucnv_countAvailable();
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    intl_error_reset(::core::ptr::null_mut());
    array_init_size(return_value, count as u32);
    zend_hash_real_init_packed((*return_value).value.arr);
    for i in 0..count {
        add_next_index_string(return_value, ucnv_getAvailableName(i));
    }
    }
}

pub fn zim_UConverter_getAliases(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut name_len: usize = 0;
    let mut error: UErrorCode = U_ZERO_ERROR;
    if zend_parse_parameters(
        num_args(execute_data),
        b"s\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut name,
        &raw mut name_len,
    ) == FAILURE
    {
        return;
    }
    intl_error_reset(::core::ptr::null_mut());
    let count = ucnv_countAliases(name, &raw mut error);
    if php_zend_type_core::value_is_positive(error) {
        throw_ufailure(::core::ptr::null_mut(), error);
        retval_bool(&mut *(return_value), false);
        return;
    }
    array_init_size(return_value, count as u32);
    zend_hash_real_init_packed((*return_value).value.arr);
    for i in 0..count {
        error = U_ZERO_ERROR;
        let alias = ucnv_getAlias(name, i, &raw mut error);
        if php_zend_type_core::value_is_positive(error) {
            throw_ufailure(::core::ptr::null_mut(), error);
            zend_array_destroy((*return_value).value.arr);
            retval_null(&mut *(return_value));
            return;
        }
        add_next_index_string(return_value, alias);
    }
    }
}

pub fn zim_UConverter_getStandards(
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
    intl_error_reset(::core::ptr::null_mut());
    let count = ucnv_countStandards();
    array_init_size(return_value, count as u32);
    zend_hash_real_init_packed((*return_value).value.arr);
    for i in 0..count {
        let mut error: UErrorCode = U_ZERO_ERROR;
        let name = ucnv_getStandard(i, &raw mut error);
        if php_zend_type_core::value_is_positive(error) {
            throw_ufailure(::core::ptr::null_mut(), error);
            zend_array_destroy((*return_value).value.arr);
            retval_null(&mut *(return_value));
            return;
        }
        add_next_index_string(return_value, name);
    }
    }
}

// ---- create/clone/free/register ----

fn conv_free_obj(object: *mut ::core::ffi::c_void) {
    unsafe {
    let objval = conv_from_zo(object);
    (*objval).convert_depth += 1;
    if php_zend_type_core::ptr_is_present((*objval).src.is_null()) {
        ucnv_close((*objval).src);
    }
    if php_zend_type_core::ptr_is_present((*objval).dest.is_null()) {
        ucnv_close((*objval).dest);
    }
    intl_error_reset(conv_err(objval) as *mut intl_error);
    zend_object_std_dtor(object);
    }
}

/// php_converter_resolve_callback
fn resolve_callback(
    fcc: *mut zend_fcall_info_cache,
    obj: *mut ::core::ffi::c_void,
    name: &[u8],
) {
    unsafe {
    let ce = ce_of_object(obj);
    let fn_table = (ce as *const u8).add(64) as *const zend_array;
    let func = zend_hash_str_find_ptr(
        fn_table,
        name.as_ptr() as *const ::core::ffi::c_char,
        name.len() - 1,
    );
    (*fcc).function_handler = func;
    (*fcc).object = obj;
    (*fcc).called_scope = ce;
    (*fcc).calling_scope = ::core::ptr::null_mut();
    (*fcc).closure = ::core::ptr::null_mut();
    }
}

fn conv_create_object(
    ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let obj = alloc_object(CONV_OBJECT_SIZE, CONV_ZO_OFFSET, ce);
    let objval = obj as *mut converter_layout;
    intl_error_init(conv_err(objval));
    let zo = obj.add(CONV_ZO_OFFSET);
    set_handlers(zo, (CONV_HANDLERS.as_ptr() as *const _));
    resolve_callback(
        &raw mut (*objval).to_cache,
        zo as *mut ::core::ffi::c_void,
        b"toucallback\0",
    );
    resolve_callback(
        &raw mut (*objval).from_cache,
        zo as *mut ::core::ffi::c_void,
        b"fromucallback\0",
    );
    zo as *mut ::core::ffi::c_void
    }
}

fn conv_clone_obj(
    object: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let old = conv_from_zo(object);
    let retval = conv_create_object(ce_of_object(object));
    let objval = conv_from_zo(retval);
    let mut error: UErrorCode = U_ZERO_ERROR;
    (*objval).src = ucnv_clone((*old).src, &raw mut error);
    if php_zend_type_core::value_is_nonpositive(error) {
        error = U_ZERO_ERROR;
        (*objval).dest = ucnv_clone((*old).dest, &raw mut error);
    }
    if php_zend_type_core::value_is_positive(error) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Failed to clone UConverter\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return retval;
    }
    set_callbacks(objval, (*objval).src);
    set_callbacks(objval, (*objval).dest);
    zend_objects_clone_members(retval, object);
    retval
    }
}

/// php_converter_minit
pub fn php_converter_minit(
    _type: ::core::ffi::c_int,
    _module_number: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let ce = register_internal_class(
        b"UConverter\0",
        &raw const CLASS_UCONVERTER_METHODS as *const zend_function_entry,
        0,
    );
    UConverter_ce_ptr.set(ce);
    for (name, value) in UCONVERTER_CONSTS {
        declare_long_const(ce, name, php_zend_helpers::ptr_read(value));
    }
    php_zend_helpers::ptr_mut(ce).create_object = Some(conv_create_object);
    php_zend_helpers::ptr_mut(ce).default_object_handlers = (CONV_HANDLERS.as_ptr() as *const _) as *const ::core::ffi::c_void;
    init_handlers(
        CONV_HANDLERS.as_ptr(),
        CONV_ZO_OFFSET as i32,
        Some(conv_free_obj),
        None,
        Some(conv_clone_obj),
    );
    SUCCESS
    }
