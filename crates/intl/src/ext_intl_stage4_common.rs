use php_zend_core::zend_string::zend_known_strings;
// Round 521 stage 4: shared plumbing for NumberFormatter +
// MessageFormatter + IntlListFormatter hand translations
// (upstream formatter/*.c and listformatter/*.c are C binding
// ICU unum_*/ulistfmt_*; msgformat/*.cpp is C++ binding ICU
// MessageFormat -- translated to Rust binding the ICU 74 C API
// umsg_*/unum_*/udat_*; ext/intl C/C++ never compiled/linked
// as-is).

use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;

pub const ZEND_ACC_DEPRECATED: u32 = 1 << 11;
pub const ZEND_ACC_NO_DYNAMIC_PROPERTIES: u32 = 1 << 13;

unsafe extern "C" {
    pub safe fn intl_errors_reset(err: *mut intl_error_layout);
    pub safe fn canonicalize_locale_string(locale: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    pub safe fn zval_get_long_func(op: *mut zval, is_strict: bool) -> i64;
    pub safe fn zval_try_get_long(op: *mut zval, failed: *mut bool) -> i64;
    pub safe fn zval_get_double_func(op: *mut zval) -> f64;
    pub safe fn convert_to_double(op: *mut zval);
    pub safe fn zend_try_assign_typed_ref_str(
        ref_: *mut zend_reference,
        str_: *mut zend_string,
    ) -> i32;
    pub safe fn get_active_class_name(space: *mut *const ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    pub safe fn zend_hash_str_find(
        ht: *const zend_array,
        key: *const ::core::ffi::c_char,
        len: usize,
    ) -> *mut zval;
    #[link_name = "uloc_getISO3Language_74"]
    pub fn uloc_getISO3Language(locale: *const ::core::ffi::c_char) -> *const ::core::ffi::c_char;
}

/// INTL_METHOD_CHECK_STATUS: true = failed (RETURN_FALSE set).
pub fn check_status(
    intern: *mut intl_object_layout,
    msg: &[u8],
    return_value: *mut zval,
) -> bool {
    unsafe {
    intl_error_set_code(::core::ptr::null_mut(), err_code(intern));
    if err_code(intern) > 0 {
        intl_errors_set_custom_msg(err_ptr(&mut *(intern)), msg.as_ptr() as *const ::core::ffi::c_char);
        retval_bool(&mut *(return_value), false);
        return true;
    }
    false
    }
}

/// INTL_CTOR_CHECK_STATUS: true = failed.
pub fn ctor_check_status(intern: *mut intl_object_layout, msg: &[u8]) -> bool {
    unsafe {
    intl_error_set_code(::core::ptr::null_mut(), err_code(intern));
    if err_code(intern) > 0 {
        intl_errors_set_custom_msg(err_ptr(&mut *(intern)), msg.as_ptr() as *const ::core::ffi::c_char);
        return true;
    }
    false
    }
}

/// INTL_METHOD_RETVAL_UTF8(obj, ustring, ulen, free_it)
pub fn retval_utf8(
    intern: *mut intl_object_layout,
    ustring: *mut u16,
    ulen: i32,
    free_it: bool,
    return_value: *mut zval,
) {
    unsafe {
    let u8str = intl_convert_utf16_to_utf8(ustring, ulen, err_code_ptr(&mut *(intern)));
    if free_it {
        _efree(ustring as *mut ::core::ffi::c_void);
    }
    if check_status(intern, b"Error converting value to UTF-8\0", return_value) {
        return;
    }
    retval_str(return_value, u8str);
    }
}

/// Fetch object + reset errors, throw if handle is NULL
/// (FORMATTER/MSG_FORMAT_METHOD_FETCH_OBJECT). Returns null
/// when the Error was thrown.
pub fn fetch_constructed(
    object: *mut zval,
    unconstructed_msg: &[u8],
) -> *mut intl_object_layout {
    unsafe {
    let intern = fetch_and_reset(object);
    if php_zend_type_core::ptr_is_absent((*intern).handle.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            unconstructed_msg.as_ptr() as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut();
    }
    intern
    }
}

/// zval_get_long() inline equivalent: delegate to the engine
/// so float overflow warnings / implicit-conversion
/// deprecations match upstream exactly.
pub fn zval_get_long(op: *mut zval) -> i64 {
    unsafe {
    let op = zval_deref(op);
    if (*op).u1 & 0xff == IS_LONG {
        (*op).value.lval
    } else {
        zval_get_long_func(op, false)
    }
    }
}
/// zval_get_double() inline equivalent.
pub fn zval_get_double(op: *mut zval) -> f64 {
    unsafe {
    let op = zval_deref(op);
    match (*op).u1 & 0xff {
        5 => f64::from_bits((*op).value.lval as u64),
        IS_LONG => (*op).value.lval as f64,
        _ => zval_get_double_func(op),
    }
    }
}
/// zval_get_tmp_string(): returns (str, tmp_to_release).
pub fn zval_get_tmp_string(op: *mut zval) -> (*mut zend_string, *mut zend_string) {
    unsafe {
    let op = zval_deref(op);
    if (*op).u1 & 0xff == IS_STRING {
        ((*op).value.str_0, ::core::ptr::null_mut())
    } else {
        let s = zval_get_string_func(op);
        (s, s)
    }
    }
}
pub fn zend_tmp_string_release(tmp: *mut zend_string) {
    if php_zend_type_core::ptr_is_present(tmp.is_null()) {
        zend_string_release_ex(tmp, false);
    }
    }

/// ZEND_TRY_ASSIGN_REF_NEW_STR(zv, str)
pub fn try_assign_ref_new_str(zv: *mut zval, str_: *mut zend_string) {
    unsafe {
    if (*zv).u1 & 0xff == IS_REFERENCE {
        let ref_ = (*zv).value.ref_0;
        let sources = *((ref_ as *const u8).add(24) as *const *mut ::core::ffi::c_void);
        if php_zend_type_core::ptr_is_present(sources.is_null()) {
            zend_try_assign_typed_ref_str(ref_, str_);
            return;
        }
        let target = (ref_ as *mut u8).add(8) as *mut zval;
        zval_ptr_safe_dtor(target);
        retval_str(target, str_);
    } else {
        zval_ptr_safe_dtor(zv);
        retval_str(zv, str_);
    }
    }
}

/// Declare a typed long class constant with extra flags,
/// returning the zend_class_constant pointer (attributes@24).
pub fn declare_long_const_flags(
    ce: *mut zend_class_entry,
    name: &[u8],
    value: i64,
    flags: u32,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut const_value = zval {
        value: zend_value { lval: value },
        u1: IS_LONG,
        u2: 0,
    };
    // zend_declare_typed_class_constant returns zend_class_constant*
    unsafe extern "C" {
        #[link_name = "zend_declare_typed_class_constant"]
        fn declare_typed(
            ce: *mut zend_class_entry,
            name: *mut zend_string,
            value: *mut zval,
            flags: ::core::ffi::c_int,
            doc_comment: *mut zend_string,
            type_0: zend_type,
        ) -> *mut ::core::ffi::c_void;
    }
    declare_typed(
        ce,
        interned(name),
        &raw mut const_value,
        flags as ::core::ffi::c_int,
        ::core::ptr::null_mut(),
        zend_type {
            ptr: ::core::ptr::null_mut(),
            type_mask: MAY_BE_LONG,
            _pad: 0,
        },
    )
    }
}

/// Add #[Deprecated(since: '8.3')] to a class constant,
/// mirroring the generated arginfo (zend_add_class_constant_
/// attribute inlined: attributes field at offset 24).
pub fn add_deprecated_since_83(class_const: *mut ::core::ffi::c_void) {
    unsafe {
    #[repr(C)]
    struct zend_attribute_arg {
        name: *mut zend_string,
        value: zval,
    }
    #[repr(C)]
    struct zend_attribute {
        name: *mut zend_string,
        lcname: *mut zend_string,
        validation_error: *mut zend_string,
        flags: u32,
        lineno: u32,
        offset: u32,
        argc: u32,
        args: [zend_attribute_arg; 1],
    }
    unsafe extern "C" {
        safe fn zend_add_attribute(
            attributes: *mut *mut ::core::ffi::c_void,
            name: *mut zend_string,
            argc: u32,
            flags: u32,
            offset: u32,
            lineno: u32,
        ) -> *mut zend_attribute;
    }
    let attributes = (class_const as *mut u8).add(24) as *mut *mut ::core::ffi::c_void;
    let attr = zend_add_attribute(
        attributes,
        (*(*zend_known_strings.as_ptr()).offset(78) as *mut _), // ZEND_STR_DEPRECATED_CAPITALIZED
        1,
        1, // ZEND_ATTRIBUTE_PERSISTENT
        0,
        0,
    );
    (*attr).args[0].value.value.str_0 = (*(*zend_known_strings.as_ptr()).offset(85) as *mut _); // ZEND_STR_8_DOT_3
    (*attr).args[0].value.u1 = IS_STRING;
    (*attr).args[0].name = (*(*zend_known_strings.as_ptr()).offset(79) as *mut _); // ZEND_STR_SINCE
    }
}

/// intl_error_reset(NULL) + INTL_METHOD_INIT_VARS prologue is
/// done by callers; this resets the global error.
pub fn reset_global_error() {
    unsafe {
    intl_error_reset(::core::ptr::null_mut());
    }
}

/// eumalloc(n): safe_emalloc(n, sizeof(UChar), 0)
pub fn eumalloc(n: i32) -> *mut u16 {
    unsafe {
    _safe_emalloc(n as usize, 2, 0) as *mut u16
    }
}

/// add_next_index_zval() inline equivalent.
pub fn add_next_index_zval(arg: *mut zval, value: *mut zval) -> i32 {
    unsafe {
    if zend_hash_next_index_insert((*arg).value.arr, value).is_null() {
        FAILURE
    } else {
        SUCCESS
    }
    }
}

/// zend_hash_str_find_ptr() inline equivalent.
pub fn zend_hash_str_find_ptr(
    ht: *const zend_array,
    key: *const ::core::ffi::c_char,
    len: usize,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let zv = zend_hash_str_find(ht, key, len);
    if php_zend_type_core::ptr_is_absent(zv.is_null()) {
        ::core::ptr::null_mut()
    } else {
        (*zv).value.ptr
    }
    }
}
