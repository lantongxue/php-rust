// Round 518 stage 1: hand translation of
// ext/intl/normalizer/normalizer_normalize.cpp (C++ has no c2rust
// path; user decision: translate C/C++ to Rust, bind ICU via its
// C API — unorm2_*_74 from libicuuc — never compile/link
// ext/intl C++ as-is). Structure and error paths mirror upstream.

#[repr(C)]
pub struct zend_string {
    _private: [u8; 0],
}
#[repr(C)]
pub struct zend_execute_data {
    _private: [u8; 0],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union zend_value {
    pub lval: i64,
    pub str_0: *mut zend_string,
    pub ptr: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct zval {
    pub value: zend_value,
    pub u1: u32,
    pub u2: u32,
}
#[repr(C)]
pub struct intl_error {
    _private: [u8; 0],
}
#[repr(C)]
pub struct UNormalizer2 {
    _private: [u8; 0],
}

type UErrorCode = i32;
const U_ZERO_ERROR: UErrorCode = 0;
const U_ILLEGAL_ARGUMENT_ERROR: UErrorCode = 1;
const U_BUFFER_OVERFLOW_ERROR: UErrorCode = 15;
const U_STRING_NOT_TERMINATED_WARNING: UErrorCode = -124;

const NORMALIZER_FORM_D: i64 = 0x4;
const NORMALIZER_FORM_KD: i64 = 0x8;
const NORMALIZER_FORM_C: i64 = 0x10;
const NORMALIZER_FORM_KC: i64 = 0x20;
const NORMALIZER_FORM_KC_CF: i64 = 0x30;
const NORMALIZER_DEFAULT: i64 = NORMALIZER_FORM_C;

const IS_NULL: u32 = 1;
const IS_FALSE: u32 = 2;
const IS_TRUE: u32 = 3;
const IS_STRING_EX: u32 = 6 | (1 << 8); // IS_STRING | IS_TYPE_REFCOUNTED<<8
const IS_OBJECT: u32 = 8;
const FAILURE: ::core::ffi::c_int = -1;

extern "C" {
    fn zend_parse_method_parameters(
        num_args: u32,
        this_ptr: *mut zval,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn zend_parse_parameters(
        num_args: u32,
        type_spec: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn zend_argument_value_error(
        arg_num: u32,
        format: *const ::core::ffi::c_char,
        ...
    );
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _safe_emalloc(
        nmemb: usize,
        size: usize,
        offset: usize,
    ) -> *mut ::core::ffi::c_void;
    fn _zend_bailout(file: *const ::core::ffi::c_char, line: u32) -> !;
    // ext_intl_intl_convert.rs (c2rust of intl_convert.c)
    fn intl_convert_utf8_to_utf16(
        target: *mut *mut u16,
        target_len: *mut i32,
        src: *const ::core::ffi::c_char,
        src_len: usize,
        status: *mut UErrorCode,
    );
    fn intl_convert_utf16_to_utf8(
        src: *const u16,
        src_len: i32,
        status: *mut UErrorCode,
    ) -> *mut zend_string;
    // ext_intl_intl_error.rs (c2rust of intl_error.c)
    fn intl_error_reset(err: *mut intl_error);
    fn intl_error_set_code(err: *mut intl_error, err_code: UErrorCode);
    fn intl_error_set_custom_msg(err: *mut intl_error, msg: *const ::core::ffi::c_char);
    fn intl_error_set(err: *mut intl_error, code: UErrorCode, msg: *const ::core::ffi::c_char);
    // ICU C API (libicuuc, versioned symbols)
    #[link_name = "unorm2_getNFCInstance_74"]
    fn unorm2_getNFCInstance(err: *mut UErrorCode) -> *const UNormalizer2;
    #[link_name = "unorm2_getNFDInstance_74"]
    fn unorm2_getNFDInstance(err: *mut UErrorCode) -> *const UNormalizer2;
    #[link_name = "unorm2_getNFKCInstance_74"]
    fn unorm2_getNFKCInstance(err: *mut UErrorCode) -> *const UNormalizer2;
    #[link_name = "unorm2_getNFKDInstance_74"]
    fn unorm2_getNFKDInstance(err: *mut UErrorCode) -> *const UNormalizer2;
    #[link_name = "unorm2_getNFKCCasefoldInstance_74"]
    fn unorm2_getNFKCCasefoldInstance(err: *mut UErrorCode) -> *const UNormalizer2;
    #[link_name = "unorm2_normalize_74"]
    fn unorm2_normalize(
        norm2: *const UNormalizer2,
        src: *const u16,
        length: i32,
        dest: *mut u16,
        capacity: i32,
        p_error_code: *mut UErrorCode,
    ) -> i32;
    #[link_name = "unorm2_isNormalized_74"]
    fn unorm2_isNormalized(
        norm2: *const UNormalizer2,
        s: *const u16,
        length: i32,
        p_error_code: *mut UErrorCode,
    ) -> i8;
    #[link_name = "unorm2_getRawDecomposition_74"]
    fn unorm2_getRawDecomposition(
        norm2: *const UNormalizer2,
        c: i32,
        decomposition: *mut u16,
        capacity: i32,
        p_error_code: *mut UErrorCode,
    ) -> i32;
}

// zend_execute_data layout (measured): This zval at offset 32,
// num_args in This.u2 at +12. getThis() is &This when it holds an
// object, else NULL.
unsafe fn this_ptr(execute_data: *mut zend_execute_data) -> *mut zval {
    let this_zval = (execute_data as *mut u8).add(32) as *mut zval;
    if (*this_zval).u1 & 0xff == IS_OBJECT {
        this_zval
    } else {
        ::core::ptr::null_mut()
    }
}
unsafe fn num_args(execute_data: *mut zend_execute_data) -> u32 {
    *((execute_data as *mut u8).add(32 + 12) as *const u32)
}

unsafe fn intl_get_normalizer(form: i64, err: *mut UErrorCode) -> *const UNormalizer2 {
    match form {
        NORMALIZER_FORM_C => unorm2_getNFCInstance(err),
        NORMALIZER_FORM_D => unorm2_getNFDInstance(err),
        NORMALIZER_FORM_KC => unorm2_getNFKCInstance(err),
        NORMALIZER_FORM_KD => unorm2_getNFKDInstance(err),
        NORMALIZER_FORM_KC_CF => unorm2_getNFKCCasefoldInstance(err),
        _ => {
            *err = U_ILLEGAL_ARGUMENT_ERROR;
            ::core::ptr::null()
        }
    }
}

unsafe fn intl_normalize(
    form: i64,
    src: *const u16,
    src_len: i32,
    dst: *mut u16,
    dst_len: i32,
    err: *mut UErrorCode,
) -> i32 {
    let norm = intl_get_normalizer(form, err);
    if *err > U_ZERO_ERROR {
        return -1;
    }
    unorm2_normalize(norm, src, src_len, dst, dst_len, err)
}

unsafe fn intl_is_normalized(
    form: i64,
    uinput: *const u16,
    uinput_len: i32,
    err: *mut UErrorCode,
) -> bool {
    let norm = intl_get_normalizer(form, err);
    if *err > U_ZERO_ERROR {
        return false;
    }
    unorm2_isNormalized(norm, uinput, uinput_len, err) != 0
}

unsafe fn retval_str(return_value: *mut zval, s: *mut zend_string) {
    (*return_value).value.str_0 = s;
    (*return_value).u1 = IS_STRING_EX;
}
unsafe fn retval_bool(return_value: *mut zval, b: bool) {
    (*return_value).u1 = if b { IS_TRUE } else { IS_FALSE };
}

/// PHP_FUNCTION(normalizer_normalize)
#[no_mangle]
pub unsafe extern "C" fn zif_normalizer_normalize(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    let mut input: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut form: i64 = NORMALIZER_DEFAULT;
    let mut input_len: usize = 0;
    let mut uinput: *mut u16 = ::core::ptr::null_mut();
    let mut uinput_len: i32 = 0;
    let mut expansion_factor: i32;
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut uret_buf: *mut u16;
    let mut uret_len: i32;
    let mut size_needed: i32;

    intl_error_reset(::core::ptr::null_mut());

    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"s|l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut input,
        &raw mut input_len,
        &raw mut form,
    ) == FAILURE
    {
        return; // RETURN_THROWS
    }

    expansion_factor = 1;
    match form {
        NORMALIZER_FORM_D => expansion_factor = 3,
        NORMALIZER_FORM_KD => expansion_factor = 3,
        NORMALIZER_FORM_C | NORMALIZER_FORM_KC | NORMALIZER_FORM_KC_CF => {}
        _ => {
            zend_argument_value_error(
                2,
                b"must be a a valid normalization form\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    }

    intl_convert_utf8_to_utf16(
        &raw mut uinput,
        &raw mut uinput_len,
        input,
        input_len,
        &raw mut status,
    );
    if status > U_ZERO_ERROR {
        intl_error_set_code(::core::ptr::null_mut(), status);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Error converting input string to UTF-16\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        if !uinput.is_null() {
            _efree(uinput as *mut ::core::ffi::c_void);
        }
        retval_bool(return_value, false);
        return;
    }

    // safe_femalloc(uret_len + 1, sizeof(UChar), 0, fallible=true);
    // the fallible variant is _safe_emalloc here only in size math:
    // upstream returns NULL on overflow -> RETURN_OOM. _safe_emalloc
    // bails on overflow instead; sizes here are bounded by the
    // already-allocated input, so overflow cannot trigger.
    uret_len = uinput_len * expansion_factor;
    uret_buf = _safe_emalloc((uret_len + 1) as usize, 2, 0) as *mut u16;
    if uret_buf.is_null() {
        _zend_bailout(b"normalizer_normalize.cpp\0" as *const u8 as *const ::core::ffi::c_char, line!());
        return;
    }

    size_needed = intl_normalize(
        form,
        uinput,
        uinput_len,
        uret_buf,
        uret_len,
        &raw mut status,
    );
    if status > U_ZERO_ERROR
        && status != U_BUFFER_OVERFLOW_ERROR
        && status != U_STRING_NOT_TERMINATED_WARNING
    {
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Error normalizing string\0".as_ptr() as *const ::core::ffi::c_char,
        );
        _efree(uret_buf as *mut ::core::ffi::c_void);
        _efree(uinput as *mut ::core::ffi::c_void);
        retval_bool(return_value, false);
        return;
    }

    if size_needed > uret_len {
        _efree(uret_buf as *mut ::core::ffi::c_void);
        uret_buf = _safe_emalloc((size_needed + 1) as usize, 2, 0) as *mut u16;
        if uret_buf.is_null() {
            _efree(uinput as *mut ::core::ffi::c_void);
            _zend_bailout(b"normalizer_normalize.cpp\0" as *const u8 as *const ::core::ffi::c_char, line!());
            return;
        }
        uret_len = size_needed;
        status = U_ZERO_ERROR;
        size_needed = intl_normalize(
            form,
            uinput,
            uinput_len,
            uret_buf,
            uret_len,
            &raw mut status,
        );
        if status > U_ZERO_ERROR {
            intl_error_set_custom_msg(
                ::core::ptr::null_mut(),
                b"Error normalizing string\0".as_ptr() as *const ::core::ffi::c_char,
            );
            _efree(uret_buf as *mut ::core::ffi::c_void);
            _efree(uinput as *mut ::core::ffi::c_void);
            retval_bool(return_value, false);
            return;
        }
    }

    _efree(uinput as *mut ::core::ffi::c_void);
    uret_len = size_needed;
    let u8str = intl_convert_utf16_to_utf8(uret_buf, uret_len, &raw mut status);
    _efree(uret_buf as *mut ::core::ffi::c_void);
    if u8str.is_null() {
        intl_error_set(
            ::core::ptr::null_mut(),
            status,
            b"error converting normalized text UTF-8\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        retval_bool(return_value, false);
        return;
    }
    retval_str(return_value, u8str);
}

/// PHP_FUNCTION(normalizer_is_normalized)
#[no_mangle]
pub unsafe extern "C" fn zif_normalizer_is_normalized(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    let mut input: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut form: i64 = NORMALIZER_DEFAULT;
    let mut input_len: usize = 0;
    let mut uinput: *mut u16 = ::core::ptr::null_mut();
    let mut uinput_len: i32 = 0;
    let mut status: UErrorCode = U_ZERO_ERROR;

    intl_error_reset(::core::ptr::null_mut());

    if zend_parse_method_parameters(
        num_args(execute_data),
        this_ptr(execute_data),
        b"s|l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut input,
        &raw mut input_len,
        &raw mut form,
    ) == FAILURE
    {
        return;
    }

    match form {
        NORMALIZER_FORM_D
        | NORMALIZER_FORM_KD
        | NORMALIZER_FORM_C
        | NORMALIZER_FORM_KC
        | NORMALIZER_FORM_KC_CF => {}
        _ => {
            zend_argument_value_error(
                2,
                b"must be a a valid normalization form\0".as_ptr()
                    as *const ::core::ffi::c_char,
            );
            return;
        }
    }

    intl_convert_utf8_to_utf16(
        &raw mut uinput,
        &raw mut uinput_len,
        input,
        input_len,
        &raw mut status,
    );
    if status > U_ZERO_ERROR {
        intl_error_set_code(::core::ptr::null_mut(), status);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Error converting string to UTF-16.\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        if !uinput.is_null() {
            _efree(uinput as *mut ::core::ffi::c_void);
        }
        retval_bool(return_value, false);
        return;
    }

    let uret = intl_is_normalized(form, uinput, uinput_len, &raw mut status);
    _efree(uinput as *mut ::core::ffi::c_void);
    if status > U_ZERO_ERROR {
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Error testing if string is the given normalization form.\0".as_ptr()
                as *const ::core::ffi::c_char,
        );
        retval_bool(return_value, false);
        return;
    }
    retval_bool(return_value, uret);
}

// ICU U8_NEXT (unicode/utf8.h): decode one code point at *offset,
// advancing offset; invalid sequences yield -1. Hand translation
// of the macro's semantics (U8_NEXT_UNSAFE core + validity checks
// via the same leading-byte ranges).
unsafe fn u8_next(s: *const u8, offset: &mut i32, length: i32) -> i32 {
    let i = *offset;
    if i >= length {
        // U8_NEXT on empty input still advances past the end, so
        // upstream's offset != length check fires ("exactly one
        // UTF-8 encoded code point").
        *offset = i + 1;
        return -1;
    }
    let b0 = *s.add(i as usize);
    if b0 < 0x80 {
        *offset = i + 1;
        return b0 as i32;
    }
    // Determine sequence length and minimum code point.
    let (len, min_cp): (i32, i32) = if (0xc2..=0xdf).contains(&b0) {
        (2, 0x80)
    } else if (0xe0..=0xef).contains(&b0) {
        (3, 0x800)
    } else if (0xf0..=0xf4).contains(&b0) {
        (4, 0x10000)
    } else {
        *offset = i + 1;
        return -1;
    };
    if i + len > length {
        *offset = length;
        return -1;
    }
    let mut cp: i32 = (b0 as i32) & (0x7f >> len);
    for k in 1..len {
        let bx = *s.add((i + k) as usize);
        if !(0x80..=0xbf).contains(&bx) {
            *offset = i + 1;
            return -1;
        }
        cp = (cp << 6) | ((bx as i32) & 0x3f);
    }
    *offset = i + len;
    if cp < min_cp || cp > 0x10ffff || (0xd800..=0xdfff).contains(&cp) {
        return -1;
    }
    cp
}

/// PHP_FUNCTION(normalizer_get_raw_decomposition)
#[no_mangle]
pub unsafe extern "C" fn zif_normalizer_get_raw_decomposition(
    execute_data: *mut zend_execute_data,
    return_value: *mut zval,
) {
    let mut input: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut input_length: usize = 0;
    let mut form: i64 = NORMALIZER_DEFAULT;
    let mut status: UErrorCode = U_ZERO_ERROR;
    let mut decomposition = [0u16; 32];

    intl_error_reset(::core::ptr::null_mut());

    // Upstream uses ZEND_PARSE_PARAMETERS_START(1, 2) Z_PARAM_STRING
    // Z_PARAM_OPTIONAL Z_PARAM_LONG; zend_parse_parameters("s|l")
    // is the equivalent slow path.
    if zend_parse_parameters(
        num_args(execute_data),
        b"s|l\0".as_ptr() as *const ::core::ffi::c_char,
        &raw mut input,
        &raw mut input_length,
        &raw mut form,
    ) == FAILURE
    {
        return;
    }

    let norm = intl_get_normalizer(form, &raw mut status);
    let mut offset: i32 = 0;
    let codepoint = u8_next(
        input as *const u8,
        &mut offset,
        input_length as i32,
    );
    if offset as usize != input_length {
        intl_error_set_code(::core::ptr::null_mut(), U_ILLEGAL_ARGUMENT_ERROR);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Input string must be exactly one UTF-8 encoded code point long.\0"
                .as_ptr() as *const ::core::ffi::c_char,
        );
        return; // return_value stays null
    }
    if !(0..=0x10ffff).contains(&codepoint) {
        intl_error_set_code(::core::ptr::null_mut(), U_ILLEGAL_ARGUMENT_ERROR);
        intl_error_set_custom_msg(
            ::core::ptr::null_mut(),
            b"Code point out of range\0".as_ptr() as *const ::core::ffi::c_char,
        );
        return;
    }
    let decomposition_length = unorm2_getRawDecomposition(
        norm,
        codepoint,
        decomposition.as_mut_ptr(),
        32,
        &raw mut status,
    );
    if decomposition_length == -1 {
        (*return_value).u1 = IS_NULL;
        return;
    }
    let s = intl_convert_utf16_to_utf8(
        decomposition.as_ptr(),
        decomposition_length,
        &raw mut status,
    );
    retval_str(return_value, s);
}
