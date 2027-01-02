// Round 520 stage 3: hand translation of
// ext/intl/transliterator/transliterator_class.c +
// transliterator_methods.c + transliterator_arginfo.h +
// the transliterator_* arginfo in php_intl_arginfo.h.
// Upstream is C binding ICU utrans_*; translated to Rust,
// ICU 74 C API bound (utrans_*_74 / uenum_*_74), ext/intl
// C/C++ never compiled/linked as-is.

use crate::ext_intl_stage2_common::*;
use crate::ext_intl_stage3_common::*;

#[repr(C)]
pub struct UTransliterator {
    _private: [u8; 0],
}
pub type UEnumeration = php_zend_layout::Uenumeration;

const TRANSLITERATOR_FORWARD: i64 = 0; // UTRANS_FORWARD
const TRANSLITERATOR_REVERSE: i64 = 1; // UTRANS_REVERSE
const E_WARNING: i32 = 1 << 1;

unsafe extern "C" {
    #[link_name = "utrans_openU_74"]
    fn utrans_openU(
        id: *const u16,
        id_len: i32,
        dir: i32,
        rules: *const u16,
        rules_len: i32,
        parse_error: *mut UParseError,
        status: *mut UErrorCode,
    ) -> *mut UTransliterator;
    #[link_name = "utrans_openInverse_74"]
    fn utrans_openInverse(
        trans: *const UTransliterator,
        status: *mut UErrorCode,
    ) -> *mut UTransliterator;
    #[link_name = "utrans_openIDs_74"]
    fn utrans_openIDs(status: *mut UErrorCode) -> *mut UEnumeration;
    #[link_name = "utrans_clone_74"]
    fn utrans_clone(
        trans: *const UTransliterator,
        status: *mut UErrorCode,
    ) -> *mut UTransliterator;
    #[link_name = "utrans_close_74"]
    fn utrans_close(trans: *mut UTransliterator);
    #[link_name = "utrans_getUnicodeID_74"]
    fn utrans_getUnicodeID(trans: *const UTransliterator, length: *mut i32) -> *const u16;
    #[link_name = "utrans_transUChars_74"]
    fn utrans_transUChars(
        trans: *const UTransliterator,
        text: *mut u16,
        text_length: *mut i32,
        text_capacity: i32,
        start: i32,
        limit: *mut i32,
        status: *mut UErrorCode,
    );
    #[link_name = "uenum_unext_74"]
    fn uenum_unext(
        en: *mut UEnumeration,
        result_length: *mut i32,
        status: *mut UErrorCode,
    ) -> *const u16;
    #[link_name = "uenum_close_74"]
    fn uenum_close(en: *mut UEnumeration);
}

pub static Transliterator_ce_ptr: php_zend_helpers::SyncCell<*mut zend_class_entry> = php_zend_helpers::SyncCell::new(::core::ptr::null_mut());
pub static Transliterator_handlers: php_zend_helpers::SyncCell<zend_object_handlers> = php_zend_helpers::SyncCell::new(zend_object_handlers {
    offset: 0,
    _pad: 0,
    free_obj: None,
    dtor_obj: None,
    clone_obj: None,
    rest: [::core::ptr::null_mut(); 22],
});

/// transliterator_object_construct()
fn transliterator_object_construct(
    object: *mut zval,
    utrans: *mut UTransliterator,
    status: *mut UErrorCode,
) -> i32 {
    unsafe {
    let to = fetch_intl_object(object);
    // assignment must happen before any return with failure
    (*to).handle = utrans as *mut ::core::ffi::c_void;
    let mut ustr_id_len: i32 = 0;
    let ustr_id = utrans_getUnicodeID(utrans, &raw mut ustr_id_len);
    let u8str = intl_convert_utf16_to_utf8(ustr_id, ustr_id_len, status);
    if php_zend_type_core::ptr_is_absent(u8str.is_null()) {
        return FAILURE;
    }
    let mut tmp = zval {
        value: zend_value { str_0: u8str },
        u1: IS_STRING_EX,
        u2: 0,
    };
    zend_update_property(
        Transliterator_ce_ptr.get(),
        (*object).value.ptr,
        b"id\0".as_ptr() as *const ::core::ffi::c_char,
        2,
        &raw mut tmp,
    );
    // GC_DELREF(u8str)
    zend_string_release_ex(u8str, false);
    SUCCESS
    }
}

fn transliterator_object_init(to: *mut intl_object_layout) {
    unsafe {
    if php_zend_type_core::ptr_is_absent(to.is_null()) {
        return;
    }
    intl_error_init(err_ptr(&mut *(to)));
    }
}
fn transliterator_object_destroy(to: *mut intl_object_layout) {
    unsafe {
    if php_zend_type_core::ptr_is_absent(to.is_null()) {
        return;
    }
    if php_zend_type_core::ptr_is_present((*to).handle.is_null()) {
        utrans_close((*to).handle as *mut UTransliterator);
        (*to).handle = ::core::ptr::null_mut();
    }
    intl_error_reset(err_ptr(&mut *(to)) as *mut intl_error);
    }
}
fn transliterator_objects_free(object: *mut ::core::ffi::c_void) {
    {
    let to = (object as *mut u8).wrapping_sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
    zend_object_std_dtor(zo_ptr(to));
    transliterator_object_destroy(to);
    }
}
fn transliterator_object_create(
    ce: *mut zend_class_entry,
) -> *mut ::core::ffi::c_void {
    {
    let intern = zend_object_alloc(INTL_OBJECT_SIZE, ce);
    zend_object_std_init(zo_ptr(intern), ce);
    object_properties_init(zo_ptr(intern), ce);
    transliterator_object_init(intern);
    zo_ptr(intern)
    }
}
fn transliterator_clone_obj(
    object: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let to_orig = (object as *mut u8).sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
    let ce = *((object as *const u8).add(16) as *const *mut zend_class_entry);
    let ret_val = (*Transliterator_ce_ptr.get()).create_object.expect("create_object")(ce);
    let to_new = (ret_val as *mut u8).sub(INTL_OBJECT_ZO_OFFSET) as *mut intl_object_layout;
    zend_objects_clone_members(zo_ptr(to_new), zo_ptr(to_orig));
    if php_zend_type_core::ptr_is_present((*to_orig).handle.is_null()) {
        let mut error: UErrorCode = U_ZERO_ERROR;
        let utrans = utrans_clone((*to_orig).handle as *const UTransliterator, &raw mut error);
        if php_zend_type_core::value_is_positive(error) {
            if php_zend_type_core::ptr_is_present(utrans.is_null()) {
                transliterator_object_destroy(to_new);
            }
            zend_throw_error(
                ::core::ptr::null_mut(),
                b"Failed to clone Transliterator\0".as_ptr() as *const ::core::ffi::c_char,
            );
        } else {
            (*to_new).handle = utrans as *mut ::core::ffi::c_void;
        }
    } else {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Cannot clone uninitialized Transliterator\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
    }
    ret_val
    }
}

/// TRANSLITERATOR_METHOD_FETCH_OBJECT with unconstructed check;
/// returns null after throwing.
fn fetch_checked(object: *mut zval) -> *mut intl_object_layout {
    unsafe {
    let to = fetch_and_reset(object);
    if php_zend_type_core::ptr_is_absent((*to).handle.is_null()) {
        zend_throw_error(
            ::core::ptr::null_mut(),
            b"Found unconstructed transliterator\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut();
    }
    to
    }
}

/// create_transliterator() helper from transliterator_methods.c
fn create_transliterator(
    str_id: *const ::core::ffi::c_char,
    str_id_len: usize,
    direction: i64,
    object: *mut zval,
) -> i32 {
    unsafe {
    let mut ustr_id: *mut u16 = ::core::ptr::null_mut();
    let mut ustr_id_len: i32 = 0;
    let mut parse_error: UParseError = ::core::mem::zeroed();
    intl_error_reset(::core::ptr::null_mut());
    if direction != TRANSLITERATOR_FORWARD && direction != TRANSLITERATOR_REVERSE {
        zend_argument_value_error(
            2,
            b"must be either Transliterator::FORWARD or Transliterator::REVERSE\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return FAILURE;
    }
    object_init_ex(object, Transliterator_ce_ptr.get());
    let to = fetch_and_reset(object);
    intl_convert_utf8_to_utf16(
        &raw mut ustr_id,
        &raw mut ustr_id_len,
        str_id,
        str_id_len,
        err_code_ptr(&mut *(to)),
    );
    if err_code(to) > 0 {
        intl_error_set_code(::core::ptr::null_mut(), err_code(to));
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"String conversion of id to UTF-16 failed\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(object);
        return FAILURE;
    }
    let utrans = utrans_openU(
        ustr_id,
        ustr_id_len,
        direction as i32,
        ::core::ptr::null(),
        -1,
        &raw mut parse_error,
        err_code_ptr(&mut *(to)),
    );
    if php_zend_type_core::ptr_is_present(ustr_id.is_null()) {
        _efree(ustr_id as *mut ::core::ffi::c_void);
    }
    if err_code(to) > 0 {
        let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        intl_error_set_code(::core::ptr::null_mut(), err_code(to));
        zend_spprintf(
            &raw mut buf,
            0,
            b"unable to open ICU transliterator with id \"%s\"\0".as_ptr()
                as *const ::core::ffi::c_char,
            str_id,
        );
        if php_zend_type_core::ptr_is_absent(buf.is_null()) {
            intl_error_set_custom_msg(
                ::core::ptr::null_mut(),
                b"unable to open ICU transliterator\0".as_ptr() as *const ::core::ffi::c_char,
            );
        } else {
            intl_error_set_custom_msg(::core::ptr::null_mut(), buf);
            _efree(buf as *mut ::core::ffi::c_void);
        }
        zval_ptr_dtor(object);
        return FAILURE;
    }
    transliterator_object_construct(object, utrans, err_code_ptr(&mut *(to)));
    if err_code(to) > 0 {
        intl_error_set_code(::core::ptr::null_mut(), err_code(to));
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"internal constructor call failed\0".as_ptr() as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(object);
        return FAILURE;
    }
    SUCCESS
    }
}

/// INTL_METHOD_CHECK_STATUS_OR_NULL equivalent; true = failed
/// (return_value already set to null, object destroyed).
fn check_status_or_null(
    to: *mut intl_object_layout,
    msg: &[u8],
    return_value: *mut zval,
) -> bool {
    unsafe {
    intl_error_set_code(::core::ptr::null_mut(), err_code(to));
    if err_code(to) > 0 {
        intl_errors_set_custom_msg(err_ptr(&mut *(to)), msg.as_ptr() as *const ::core::ffi::c_char);
        zval_ptr_dtor(return_value);
        retval_null(&mut *(return_value));
        return true;
    }
    false
    }
}
#[no_mangle]

pub fn zif_transliterator_create(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut str_id: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut str_id_len: usize = 0;
    let mut direction: i64 = TRANSLITERATOR_FORWARD;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"s|l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut str_id,
        &raw mut str_id_len,
        &raw mut direction,
    ) == FAILURE
    {
        return;
    }
    let res = create_transliterator(str_id, str_id_len, direction, return_value);
    if res == FAILURE {
        retval_null(&mut *(return_value));
    }
    }
}
#[no_mangle]

pub fn zif_transliterator_create_from_rules(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut str_rules: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut str_rules_len: usize = 0;
    let mut ustr_rules: *mut u16 = ::core::ptr::null_mut();
    let mut ustr_rules_len: i32 = 0;
    let mut direction: i64 = TRANSLITERATOR_FORWARD;
    let mut parse_error: UParseError = ::core::mem::zeroed();
    let id: [u16; 13] = [
        0x52, 0x75, 0x6C, 0x65, 0x73, 0x54, 0x72, 0x61, 0x6E, 0x73, 0x50, 0x48, 0x50,
    ]; // RulesTransPHP
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"s|l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut str_rules,
        &raw mut str_rules_len,
        &raw mut direction,
    ) == FAILURE
    {
        return;
    }
    if direction != TRANSLITERATOR_FORWARD && direction != TRANSLITERATOR_REVERSE {
        zend_argument_value_error(
            2,
            b"must be either Transliterator::FORWARD or Transliterator::REVERSE\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        return;
    }
    object_init_ex(return_value, Transliterator_ce_ptr.get());
    let to = fetch_and_reset(return_value);
    intl_convert_utf8_to_utf16(
        &raw mut ustr_rules,
        &raw mut ustr_rules_len,
        str_rules,
        str_rules_len,
        err_code_ptr(&mut *(to)),
    );
    if check_status_or_null(
        to,
        b"String conversion of rules to UTF-16 failed\0",
        return_value,
    ) {
        return;
    }
    let utrans = utrans_openU(
        id.as_ptr(),
        13,
        direction as i32,
        ustr_rules,
        ustr_rules_len,
        &raw mut parse_error,
        err_code_ptr(&mut *(to)),
    );
    if php_zend_type_core::ptr_is_present(ustr_rules.is_null()) {
        _efree(ustr_rules as *mut ::core::ffi::c_void);
    }
    intl_error_set_code(::core::ptr::null_mut(), err_code(to));
    if err_code(to) > 0 {
        let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        let parse_error_str = intl_parse_error_to_string(&raw mut parse_error);
        zend_spprintf(
            &raw mut msg,
            0,
            b"unable to create ICU transliterator from rules (%s)\0".as_ptr()
                as *const ::core::ffi::c_char,
            if php_zend_type_core::ptr_is_present(parse_error_str.s.is_null()) {
                zstr_val(parse_error_str.s)
            } else {
                b"\0".as_ptr() as *mut ::core::ffi::c_char
            },
        );
        // smart_str_free(&parse_error_str)
        if php_zend_type_core::ptr_is_present(parse_error_str.s.is_null()) {
            zend_string_release_ex(parse_error_str.s, false);
        }
        if php_zend_type_core::ptr_is_present(msg.is_null()) {
            intl_errors_set_custom_msg(err_ptr(&mut *(to)), msg);
            _efree(msg as *mut ::core::ffi::c_void);
        }
        zval_ptr_dtor(return_value);
        retval_null(&mut *(return_value));
        return;
    }
    transliterator_object_construct(return_value, utrans, err_code_ptr(&mut *(to)));
    check_status_or_null(to, b"internal constructor call failed\0", return_value);
    }
}
#[no_mangle]

pub fn zif_transliterator_create_inverse(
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
        Transliterator_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let to_orig = fetch_checked(object);
    if php_zend_type_core::ptr_is_absent(to_orig.is_null()) {
        return;
    }
    object_init_ex(return_value, Transliterator_ce_ptr.get());
    let to = fetch_and_reset(return_value);
    let utrans = utrans_openInverse(
        (*to_orig).handle as *const UTransliterator,
        err_code_ptr(&mut *(to)),
    );
    if check_status_or_null(
        to,
        b"could not create inverse ICU transliterator\0",
        return_value,
    ) {
        return;
    }
    transliterator_object_construct(return_value, utrans, err_code_ptr(&mut *(to)));
    check_status_or_null(to, b"internal constructor call failed\0", return_value);
    }
}
#[no_mangle]

pub fn zif_transliterator_list_ids(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut status: UErrorCode = U_ZERO_ERROR;
    intl_error_reset(::core::ptr::null_mut());
    if zend_parse_parameters(
        num_args(execute_data),
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    ) == FAILURE
    {
        return;
    }
    let en = utrans_openIDs(&raw mut status);
    // INTL_CHECK_STATUS(status, ...)
    intl_error_set_code(::core::ptr::null_mut(), status);
    if php_zend_type_core::value_is_positive(status) {
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Failed to obtain registered transliterators\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        return;
    }
    array_init(return_value);
    loop {
        let mut elem_len: i32 = 0;
        let elem = uenum_unext(en, &raw mut elem_len, &raw mut status);
        if php_zend_type_core::ptr_is_absent(elem.is_null()) {
            break;
        }
        let el = intl_convert_utf16_to_utf8(elem, elem_len, &raw mut status);
        if php_zend_type_core::ptr_is_absent(el.is_null()) {
            break;
        }
        add_next_index_str(return_value, el);
    }
    uenum_close(en);
    intl_error_set_code(::core::ptr::null_mut(), status);
    if php_zend_type_core::value_is_positive(status) {
        zend_array_destroy((*return_value).value.arr);
        retval_bool(&mut *(return_value), false);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Failed to build array of registered transliterators\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
    }
    }
}
#[no_mangle]

pub fn zif_transliterator_transliterate(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    unsafe {
    let mut str_: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut str_len: usize = 0;
    let mut ustr: *mut u16 = ::core::ptr::null_mut();
    let mut uresult: *mut u16 = ::core::ptr::null_mut();
    let mut ustr_len: i32 = 0;
    let mut start: i64 = 0;
    let mut limit: i64 = -1;
    let mut success = false;
    let mut tmp_object = zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    };
    intl_error_reset(::core::ptr::null_mut());
    let this = this_ptr(execute_data);
    let is_method = php_zend_type_core::ptr_is_present(this.is_null());
    let mut object: *mut zval;
    if !is_method {
        // Z_PARAM_OBJ_OF_CLASS_OR_STR(arg1_obj, Transliterator_ce_ptr.get(), arg1_str)
        // zend_parse_parameters format equivalent: "O!s" is not
        // equivalent; use the dedicated parse via "z" then manual
        // type check mirroring Z_PARAM_OBJ_OF_CLASS_OR_STR.
        let mut arg1: *mut zval = ::core::ptr::null_mut();
        if zend_parse_parameters(
            num_args(execute_data),
            b"zs|ll\0".as_ptr() as *const ::core::ffi::c_char,
            &raw mut arg1,
            &raw mut str_,
            &raw mut str_len,
            &raw mut start,
            &raw mut limit,
        ) == FAILURE
        {
            return;
        }
        let arg1 = zval_deref(arg1);
        // Z_PARAM_OBJ_OF_CLASS_OR_STR: non-Transliterator values
        // fall through to zend_parse_arg_str (coercive string
        // conversion, incl. Stringable objects).
        let mut coerced: *mut zend_string = ::core::ptr::null_mut();
        if (*arg1).u1 & 0xff != IS_STRING
            && !((*arg1).u1 & 0xff == IS_OBJECT
                && instanceof_transliterator(
                    *(((*arg1).value.ptr as *const u8).add(16)
                        as *const *mut zend_class_entry),
                ))
        {
            match (*arg1).u1 & 0xff {
                IS_OBJECT => {
                    let zo = (*arg1).value.ptr;
                    let handlers = *((zo as *const u8).add(24) as *const *const u8);
                    let cast_object: php_zend_layout::OptRustFn3<*mut ::core::ffi::c_void, *mut zval, i32, i32> = ::core::mem::transmute(*(handlers.add(144) as *const usize));
                    let mut tmp = zval {
                        value: zend_value { lval: 0 },
                        u1: IS_NULL,
                        u2: 0,
                    };
                    let ok = match cast_object {
                        Some(f) => f(zo, &raw mut tmp, IS_STRING as i32) == SUCCESS,
                        None => false,
                    };
                    if ok && tmp.u1 & 0xff == IS_STRING {
                        coerced = tmp.value.str_0;
                    } else {
                        zval_ptr_dtor(&raw mut tmp);
                        if !eg_exception().is_null() {
                            return;
                        }
                    }
                }
                IS_LONG | 5 /* IS_DOUBLE */ | IS_TRUE | IS_FALSE | IS_NULL => {
                    coerced = zval_get_string(arg1);
                }
                _ => {}
            }
            if php_zend_type_core::ptr_is_absent(coerced.is_null()) {
                zend_argument_type_error(
                    1,
                    b"must be of type Transliterator|string, %s given\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    zend_zval_type_name(arg1),
                );
                return;
            }
        }
        if (*arg1).u1 & 0xff == IS_STRING || php_zend_type_core::ptr_is_present(coerced.is_null()) {
            let arg1_str = if php_zend_type_core::ptr_is_present(coerced.is_null()) {
                coerced
            } else {
                (*arg1).value.str_0
            };
            object = &raw mut tmp_object;
            let res = create_transliterator(zstr_val(arg1_str), zstr_len(arg1_str), TRANSLITERATOR_FORWARD, object);
            if res == FAILURE {
                if eg_exception().is_null() {
                    let message = intl_error_get_message(::core::ptr::null_mut());
                    php_error_docref(
                        ::core::ptr::null(),
                        E_WARNING,
                        b"Could not create transliterator with ID \"%s\" (%s)\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        zstr_val(arg1_str),
                        zstr_val(message),
                    );
                    zend_string_free(message);
                }
                tmp_object.u1 = IS_UNDEF;
                if php_zend_type_core::ptr_is_present(coerced.is_null()) {
                    zend_string_release_ex(coerced, false);
                }
                retval_bool(&mut *(return_value), false);
                return;
            }
            if php_zend_type_core::ptr_is_present(coerced.is_null()) {
                zend_string_release_ex(coerced, false);
            }
        } else if (*arg1).u1 & 0xff == IS_OBJECT
            && instanceof_transliterator(
                *(((*arg1).value.ptr as *const u8).add(16) as *const *mut zend_class_entry),
            )
        {
            zval_obj_copy(&raw mut tmp_object, (*arg1).value.ptr);
            object = &raw mut tmp_object;
        } else {
            // Z_PARAM_OBJ_OF_CLASS_OR_STR failure
            zend_argument_type_error(
                1,
                b"must be of type Transliterator|string, %s given\0".as_ptr()
                    as *const ::core::ffi::c_char,
                zend_zval_type_name(arg1),
            );
            return;
        }
    } else {
        object = this;
        if zend_parse_parameters(
            num_args(execute_data),
            b"s|ll\0".as_ptr() as *const ::core::ffi::c_char,
            &raw mut str_,
            &raw mut str_len,
            &raw mut start,
            &raw mut limit,
        ) == FAILURE
        {
            return;
        }
    }
    if crate::intl_core::transliterate_range_error(start, limit) == 1 {
        zend_argument_value_error(
            if is_method { 3 } else { 4 },
            b"must be greater than or equal to -1\0".as_ptr() as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(&raw mut tmp_object);
        return;
    }
    if crate::intl_core::transliterate_range_error(start, limit) == 2 {
        zend_argument_value_error(
            if is_method { 2 } else { 3 },
            b"must be greater than or equal to 0\0".as_ptr() as *const ::core::ffi::c_char,
        );
        zval_ptr_dtor(&raw mut tmp_object);
        return;
    }
    if crate::intl_core::transliterate_range_error(start, limit) == 3 {
        zend_argument_value_error(
            if is_method { 2 } else { 3 },
            b"must be less than or equal to argument #%d ($end)\0".as_ptr()
                as *const ::core::ffi::c_char,
            if is_method { 3 } else { 4 },
        );
        zval_ptr_dtor(&raw mut tmp_object);
        return;
    }
    let to = fetch_checked(object);
    if php_zend_type_core::ptr_is_absent(to.is_null()) {
        zval_ptr_dtor(&raw mut tmp_object);
        return;
    }
    intl_convert_utf8_to_utf16(
        &raw mut ustr,
        &raw mut ustr_len,
        str_,
        str_len,
        err_code_ptr(&mut *(to)),
    );
    // INTL_METHOD_CHECK_STATUS_OR_GOTO(to, msg, cleanup_object)
    intl_error_set_code(::core::ptr::null_mut(), err_code(to));
    if err_code(to) > 0 {
        intl_errors_set_custom_msg(
            err_ptr(&mut *(to)),
            b"String conversion of string to UTF-16 failed\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        retval_bool(&mut *(return_value), false);
        zval_ptr_dtor(&raw mut tmp_object);
        return;
    }
    if start > ustr_len as i64 || (limit != -1 && limit > ustr_len as i64) {
        let mut msg: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
        zend_spprintf(
            &raw mut msg,
            0,
            b"Neither \"start\" nor the \"end\" arguments can exceed the number of UTF-16 code units (in this case, %d)\0"
                .as_ptr() as *const ::core::ffi::c_char,
            ustr_len,
        );
        if php_zend_type_core::ptr_is_present(msg.is_null()) {
            intl_errors_set(err_ptr(&mut *(to)), U_ILLEGAL_ARGUMENT_ERROR, msg);
            _efree(msg as *mut ::core::ffi::c_void);
        }
        // goto cleanup (success = 0)
        if php_zend_type_core::ptr_is_present(ustr.is_null()) {
            _efree(ustr as *mut ::core::ffi::c_void);
        }
        retval_bool(&mut *(return_value), false);
        zval_ptr_dtor(&raw mut tmp_object);
        return;
    }
    uresult = _safe_emalloc(ustr_len as usize, 2, 2) as *mut u16;
    let mut capacity: i32 = ustr_len + 1;
    let mut uresult_len: i32;
    loop {
        let mut temp_limit: i32 = if limit == -1 { ustr_len } else { limit as i32 };
        php_zend_helpers::c_copy_nonoverlapping(ustr, uresult, ustr_len as usize);
        uresult_len = ustr_len;
        utrans_transUChars(
            (*to).handle as *const UTransliterator,
            uresult,
            &raw mut uresult_len,
            capacity,
            start as i32,
            &raw mut temp_limit,
            err_code_ptr(&mut *(to)),
        );
        if err_code(to) == U_BUFFER_OVERFLOW_ERROR {
            _efree(uresult as *mut ::core::ffi::c_void);
            uresult = _safe_emalloc(uresult_len as usize, 2, 2) as *mut u16;
            capacity = uresult_len + 1;
            intl_error_reset(err_ptr(&mut *(to)) as *mut intl_error);
        } else if err_code(to) == U_STRING_NOT_TERMINATED_WARNING {
            uresult = _safe_erealloc(
                uresult as *mut ::core::ffi::c_void,
                uresult_len as usize,
                2,
                2,
            ) as *mut u16;
            intl_error_reset(err_ptr(&mut *(to)) as *mut intl_error);
            break;
        } else if err_code(to) > 0 {
            intl_error_set_code(::core::ptr::null_mut(), err_code(to));
            intl_errors_set_custom_msg(
                err_ptr(&mut *(to)),
                b"transliteration failed\0".as_ptr() as *const ::core::ffi::c_char,
            );
            if php_zend_type_core::ptr_is_present(ustr.is_null()) {
                _efree(ustr as *mut ::core::ffi::c_void);
            }
            if php_zend_type_core::ptr_is_present(uresult.is_null()) {
                _efree(uresult as *mut ::core::ffi::c_void);
            }
            retval_bool(&mut *(return_value), false);
            zval_ptr_dtor(&raw mut tmp_object);
            return;
        } else {
            break;
        }
    }
    *uresult.add(uresult_len as usize) = 0;
    success = true;
    if php_zend_type_core::ptr_is_present(ustr.is_null()) {
        _efree(ustr as *mut ::core::ffi::c_void);
    }
    if success {
        // INTL_METHOD_RETVAL_UTF8(to, uresult, uresult_len, 1)
        let u8str = intl_convert_utf16_to_utf8(uresult, uresult_len, err_code_ptr(&mut *(to)));
        _efree(uresult as *mut ::core::ffi::c_void);
        intl_error_set_code(::core::ptr::null_mut(), err_code(to));
        if err_code(to) > 0 {
            intl_errors_set_custom_msg(
                err_ptr(&mut *(to)),
                b"Error converting value to UTF-8\0".as_ptr() as *const ::core::ffi::c_char,
            );
            retval_bool(&mut *(return_value), false);
        } else {
            retval_str(return_value, u8str);
        }
    }
    zval_ptr_dtor(&raw mut tmp_object);
    }
}

unsafe extern "C" {
    safe fn zend_zval_type_name(zv: *mut zval) -> *const ::core::ffi::c_char;
}

/// instanceof_function(ce, Transliterator_ce_ptr.get()) via parent
/// chain (ce->parent at offset 16).
fn instanceof_transliterator(mut ce: *mut zend_class_entry) -> bool {
    unsafe {
    while php_zend_type_core::ptr_is_present(ce.is_null()) {
        if ce == Transliterator_ce_ptr.get() {
            return true;
        }
        ce = *((ce as *const u8).add(16) as *const *mut zend_class_entry);
    }
    false
    }
}

pub fn zim_Transliterator___construct(
    _execute_data: *mut zend_execute_data,
    _return_value: *mut zval,
) {
    {
    zend_throw_exception(
        ::core::ptr::null_mut(),
        b"An object of this type cannot be created with the new operator.\0".as_ptr()
            as *const ::core::ffi::c_char,
        0,
    );
    }
}
#[no_mangle]

pub fn zif_transliterator_get_error_code(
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
        Transliterator_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let to = fetch_intl_object(object);
    retval_long(&mut *(return_value), err_code(to) as i64);
    }
}
#[no_mangle]

pub fn zif_transliterator_get_error_message(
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
        Transliterator_ce_ptr.get(),
    ) == FAILURE
    {
        return;
    }
    let to = fetch_intl_object(object);
    let message = intl_error_get_message(err_ptr(&mut *(to)));
    retval_str(return_value, message);
    }
}

// ---- arginfo (transliterator_arginfo.h + php_intl_arginfo.h) ----

pub static ARGINFO_CLASS_TRANSLITERATOR___CONSTRUCT: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic(    [arg_info(0usize as *const ::core::ffi::c_char, 0, ::core::ptr::null())]);
pub static ARGINFO_CLASS_TRANSLITERATOR_CREATE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info_obj(
        1usize as *const ::core::ffi::c_char,
        b"Transliterator\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_NULL | TENTATIVE,
        ::core::ptr::null(),
    ),
    arg_info(b"id\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(
        b"direction\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_LONG,
        b"Transliterator::FORWARD\0".as_ptr() as *const ::core::ffi::c_char,
    ),
]);
pub static ARGINFO_CLASS_TRANSLITERATOR_CREATEFROMRULES: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info_obj(
        1usize as *const ::core::ffi::c_char,
        b"Transliterator\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_NULL | TENTATIVE,
        ::core::ptr::null(),
    ),
    arg_info(b"rules\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(
        b"direction\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_LONG,
        b"Transliterator::FORWARD\0".as_ptr() as *const ::core::ffi::c_char,
    ),
]);
pub static ARGINFO_CLASS_TRANSLITERATOR_CREATEINVERSE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic(    [arg_info_obj(
        0usize as *const ::core::ffi::c_char,
        b"Transliterator\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_NULL | TENTATIVE,
        ::core::ptr::null(),
    )]);
pub static ARGINFO_CLASS_TRANSLITERATOR_LISTIDS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([arg_info(
    0usize as *const ::core::ffi::c_char,
    MAY_BE_ARRAY | MAY_BE_FALSE | TENTATIVE,
    ::core::ptr::null(),
)]);
pub static ARGINFO_CLASS_TRANSLITERATOR_TRANSLITERATE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 4]> = php_zend_helpers::SyncStatic([
    arg_info(
        1usize as *const ::core::ffi::c_char,
        MAY_BE_STRING | MAY_BE_FALSE | TENTATIVE,
        ::core::ptr::null(),
    ),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(
        b"start\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_LONG,
        b"0\0".as_ptr() as *const ::core::ffi::c_char,
    ),
    arg_info(
        b"end\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_LONG,
        b"-1\0".as_ptr() as *const ::core::ffi::c_char,
    ),
]);
pub static ARGINFO_CLASS_TRANSLITERATOR_GETERRORCODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic(    [arg_info(
        0usize as *const ::core::ffi::c_char,
        MAY_BE_LONG | TENTATIVE,
        ::core::ptr::null(),
    )]);
pub static ARGINFO_CLASS_TRANSLITERATOR_GETERRORMESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic(    [arg_info(
        0usize as *const ::core::ffi::c_char,
        MAY_BE_STRING | TENTATIVE,
        ::core::ptr::null(),
    )]);

static CLASS_TRANSLITERATOR_METHODS: php_zend_helpers::SyncStatic<[zend_function_entry; 9]> = php_zend_helpers::SyncStatic([
    method_entry(
        b"__construct\0",
        Some(zim_Transliterator___construct),
        &raw const ARGINFO_CLASS_TRANSLITERATOR___CONSTRUCT.0 as *const zend_internal_arg_info,
        0,
        ZEND_ACC_PRIVATE | ZEND_ACC_FINAL,
    ),
    method_entry(
        b"create\0",
        Some(zif_transliterator_create),
        &raw const ARGINFO_CLASS_TRANSLITERATOR_CREATE.0 as *const zend_internal_arg_info,
        2,
        ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
    ),
    method_entry(
        b"createFromRules\0",
        Some(zif_transliterator_create_from_rules),
        &raw const ARGINFO_CLASS_TRANSLITERATOR_CREATEFROMRULES.0
            as *const zend_internal_arg_info,
        2,
        ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
    ),
    method_entry(
        b"createInverse\0",
        Some(zif_transliterator_create_inverse),
        &raw const ARGINFO_CLASS_TRANSLITERATOR_CREATEINVERSE.0 as *const zend_internal_arg_info,
        0,
        ZEND_ACC_PUBLIC,
    ),
    method_entry(
        b"listIDs\0",
        Some(zif_transliterator_list_ids),
        &raw const ARGINFO_CLASS_TRANSLITERATOR_LISTIDS.0 as *const zend_internal_arg_info,
        0,
        ZEND_ACC_PUBLIC | ZEND_ACC_STATIC,
    ),
    method_entry(
        b"transliterate\0",
        Some(zif_transliterator_transliterate),
        &raw const ARGINFO_CLASS_TRANSLITERATOR_TRANSLITERATE.0 as *const zend_internal_arg_info,
        3,
        ZEND_ACC_PUBLIC,
    ),
    method_entry(
        b"getErrorCode\0",
        Some(zif_transliterator_get_error_code),
        &raw const ARGINFO_CLASS_TRANSLITERATOR_GETERRORCODE.0 as *const zend_internal_arg_info,
        0,
        ZEND_ACC_PUBLIC,
    ),
    method_entry(
        b"getErrorMessage\0",
        Some(zif_transliterator_get_error_message),
        &raw const ARGINFO_CLASS_TRANSLITERATOR_GETERRORMESSAGE.0
            as *const zend_internal_arg_info,
        0,
        ZEND_ACC_PUBLIC,
    ),
    method_entry_end(),
]);

// Procedural arginfo (php_intl_arginfo.h, non-tentative returns)
pub static ARGINFO_TRANSLITERATOR_CREATE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info_obj(
        1usize as *const ::core::ffi::c_char,
        b"Transliterator\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_NULL,
        ::core::ptr::null(),
    ),
    arg_info(b"id\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(
        b"direction\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_LONG,
        b"Transliterator::FORWARD\0".as_ptr() as *const ::core::ffi::c_char,
    ),
]);
pub static ARGINFO_TRANSLITERATOR_CREATE_FROM_RULES: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 3]> = php_zend_helpers::SyncStatic([
    arg_info_obj(
        1usize as *const ::core::ffi::c_char,
        b"Transliterator\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_NULL,
        ::core::ptr::null(),
    ),
    arg_info(b"rules\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(
        b"direction\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_LONG,
        b"Transliterator::FORWARD\0".as_ptr() as *const ::core::ffi::c_char,
    ),
]);
pub static ARGINFO_TRANSLITERATOR_LIST_IDS: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 1]> = php_zend_helpers::SyncStatic([arg_info(
    0usize as *const ::core::ffi::c_char,
    MAY_BE_ARRAY | MAY_BE_FALSE,
    ::core::ptr::null(),
)]);
pub static ARGINFO_TRANSLITERATOR_CREATE_INVERSE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info_obj(
        1usize as *const ::core::ffi::c_char,
        b"Transliterator\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_NULL,
        ::core::ptr::null(),
    ),
    arg_info_obj(
        b"transliterator\0".as_ptr() as *const ::core::ffi::c_char,
        b"Transliterator\0".as_ptr() as *const ::core::ffi::c_char, 0,
        ::core::ptr::null(),
    ),
]);
pub static ARGINFO_TRANSLITERATOR_TRANSLITERATE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 5]> = php_zend_helpers::SyncStatic([
    arg_info(
        2usize as *const ::core::ffi::c_char,
        MAY_BE_STRING | MAY_BE_FALSE,
        ::core::ptr::null(),
    ),
    arg_info_obj(
        b"transliterator\0".as_ptr() as *const ::core::ffi::c_char,
        b"Transliterator\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_STRING,
        ::core::ptr::null(),
    ),
    arg_info(b"string\0".as_ptr() as *const ::core::ffi::c_char, MAY_BE_STRING, ::core::ptr::null()),
    arg_info(
        b"start\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_LONG,
        b"0\0".as_ptr() as *const ::core::ffi::c_char,
    ),
    arg_info(
        b"end\0".as_ptr() as *const ::core::ffi::c_char,
        MAY_BE_LONG,
        b"-1\0".as_ptr() as *const ::core::ffi::c_char,
    ),
]);
pub static ARGINFO_TRANSLITERATOR_GET_ERROR_CODE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(
        1usize as *const ::core::ffi::c_char,
        MAY_BE_LONG,
        ::core::ptr::null(),
    ),
    arg_info_obj(
        b"transliterator\0".as_ptr() as *const ::core::ffi::c_char,
        b"Transliterator\0".as_ptr() as *const ::core::ffi::c_char, 0,
        ::core::ptr::null(),
    ),
]);
pub static ARGINFO_TRANSLITERATOR_GET_ERROR_MESSAGE: php_zend_helpers::SyncStatic<[zend_internal_arg_info; 2]> = php_zend_helpers::SyncStatic([
    arg_info(
        1usize as *const ::core::ffi::c_char,
        MAY_BE_STRING,
        ::core::ptr::null(),
    ),
    arg_info_obj(
        b"transliterator\0".as_ptr() as *const ::core::ffi::c_char,
        b"Transliterator\0".as_ptr() as *const ::core::ffi::c_char, 0,
        ::core::ptr::null(),
    ),
]);

fn register_class_transliterator() -> *mut zend_class_entry {
    unsafe {
    let class_entry = register_internal_class(
        b"Transliterator\0",
        &raw const CLASS_TRANSLITERATOR_METHODS as *const zend_function_entry,
        ZEND_ACC_NOT_SERIALIZABLE,
    );
    declare_long_const(class_entry, b"FORWARD\0", TRANSLITERATOR_FORWARD);
    declare_long_const(class_entry, b"REVERSE\0", TRANSLITERATOR_REVERSE);
    // public readonly string $id
    let mut default_value = zval {
        value: zend_value { lval: 0 },
        u1: IS_UNDEF,
        u2: 0,
    };
    zend_declare_typed_property(
        class_entry,
        zend_string_init(b"id\0".as_ptr() as *const ::core::ffi::c_char, 2, true),
        &raw mut default_value,
        (ZEND_ACC_PUBLIC | ZEND_ACC_READONLY) as ::core::ffi::c_int,
        ::core::ptr::null_mut(),
        zend_type {
            ptr: ::core::ptr::null_mut(),
            type_mask: MAY_BE_STRING,
            _pad: 0,
        },
    );
    class_entry
    }
}

/// transliterator_register_Transliterator_class()
pub fn transliterator_register_Transliterator_class() {
    unsafe {
    Transliterator_ce_ptr.set(register_class_transliterator());
    (*Transliterator_ce_ptr.get()).create_object = Some(transliterator_object_create);
    (*Transliterator_ce_ptr.get()).default_object_handlers =
        (Transliterator_handlers.as_ptr() as *const _) as *const ::core::ffi::c_void;
    php_zend_helpers::c_copy_nonoverlapping(
        &raw const std_object_handlers as *const _,
        Transliterator_handlers.as_ptr(),
        1,
    );
    (*Transliterator_handlers.as_ptr()).offset = INTL_OBJECT_ZO_OFFSET as i32;
    (*Transliterator_handlers.as_ptr()).free_obj = Some(transliterator_objects_free);
    (*Transliterator_handlers.as_ptr()).clone_obj = Some(transliterator_clone_obj);
    }
}
