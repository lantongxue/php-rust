extern "C" {
    fn uriHexdigToIntA(hexdig: ::core::ffi::c_char) -> ::core::ffi::c_uchar;
    fn uriHexToLetterExA(
        value: ::core::ffi::c_uint,
        uppercase: UriBool,
    ) -> ::core::ffi::c_char;
    fn uriHexdigToIntW(hexdig: wchar_t) -> ::core::ffi::c_uchar;
    fn uriHexToLetterExW(value: ::core::ffi::c_uint, uppercase: UriBool) -> wchar_t;
}
pub type UriBool = ::core::ffi::c_int;
pub type wchar_t = i32;
pub type UriBreakConversionEnum = ::core::ffi::c_uint;
pub const URI_BR_DONT_TOUCH: UriBreakConversionEnum = 3;
pub const URI_BR_TO_MAC: UriBreakConversionEnum = 2;
pub const URI_BR_TO_WINDOWS: UriBreakConversionEnum = 1;
pub const URI_BR_TO_UNIX: UriBreakConversionEnum = 0;
pub const URI_BR_TO_CR: UriBreakConversionEnum = 2;
pub const URI_BR_TO_CRLF: UriBreakConversionEnum = 1;
pub const URI_BR_TO_LF: UriBreakConversionEnum = 0;
pub type UriBreakConversion = UriBreakConversionEnum;
pub const URI_TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const URI_FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn uriEscapeA(
    mut in_0: *const ::core::ffi::c_char,
    mut out: *mut ::core::ffi::c_char,
    mut spaceToPlus: UriBool,
    mut normalizeBreaks: UriBool,
) -> *mut ::core::ffi::c_char {
    return uriEscapeExA(
        in_0,
        ::core::ptr::null::<::core::ffi::c_char>(),
        out,
        spaceToPlus,
        normalizeBreaks,
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriEscapeExA(
    mut inFirst: *const ::core::ffi::c_char,
    mut inAfterLast: *const ::core::ffi::c_char,
    mut out: *mut ::core::ffi::c_char,
    mut spaceToPlus: UriBool,
    mut normalizeBreaks: UriBool,
) -> *mut ::core::ffi::c_char {
    let mut read: *const ::core::ffi::c_char = inFirst;
    let mut write: *mut ::core::ffi::c_char = out;
    let mut prevWasCr: UriBool = URI_FALSE;
    if php_zend_type_core::ptr_is_absent(out.is_null()) || inFirst == out as *const ::core::ffi::c_char {
        return ::core::ptr::null_mut::<::core::ffi::c_char>()
    } else if php_zend_type_core::ptr_is_absent(inFirst.is_null()) {
        if php_zend_type_core::ptr_is_present(out.is_null()) {
            *out.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                as ::core::ffi::c_char;
        }
        return out;
    }
    loop {
        if php_zend_type_core::ptr_is_present(inAfterLast.is_null()) && read >= inAfterLast {
            *write.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                as ::core::ffi::c_char;
            return write;
        }
        match *read.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int {
            0 => {
                *write.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                    as ::core::ffi::c_char;
                return write;
            }
            32 => {
                if php_zend_type_core::value_is_nonzero(spaceToPlus) {
                    *write.offset(0 as ::core::ffi::c_int as isize) = '+' as i32
                        as ::core::ffi::c_char;
                    write = write.offset(1);
                } else {
                    *write.offset(0 as ::core::ffi::c_int as isize) = '%' as i32
                        as ::core::ffi::c_char;
                    *write.offset(1 as ::core::ffi::c_int as isize) = '2' as i32
                        as ::core::ffi::c_char;
                    *write.offset(2 as ::core::ffi::c_int as isize) = '0' as i32
                        as ::core::ffi::c_char;
                    write = write.offset(3 as ::core::ffi::c_int as isize);
                }
                prevWasCr = URI_FALSE as UriBool;
            }
            65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104
            | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111
            | 79 | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118
            | 86 | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52
            | 53 | 54 | 55 | 56 | 57 | 45 | 46 | 95 | 126 => {
                *write.offset(0 as ::core::ffi::c_int as isize) = *read
                    .offset(0 as ::core::ffi::c_int as isize);
                write = write.offset(1);
                prevWasCr = URI_FALSE as UriBool;
            }
            10 => {
                if php_zend_type_core::value_is_nonzero(normalizeBreaks) {
                    if php_zend_type_core::value_is_zero(prevWasCr) {
                        *write.offset(0 as ::core::ffi::c_int as isize) = '%' as i32
                            as ::core::ffi::c_char;
                        *write.offset(1 as ::core::ffi::c_int as isize) = '0' as i32
                            as ::core::ffi::c_char;
                        *write.offset(2 as ::core::ffi::c_int as isize) = 'D' as i32
                            as ::core::ffi::c_char;
                        *write.offset(3 as ::core::ffi::c_int as isize) = '%' as i32
                            as ::core::ffi::c_char;
                        *write.offset(4 as ::core::ffi::c_int as isize) = '0' as i32
                            as ::core::ffi::c_char;
                        *write.offset(5 as ::core::ffi::c_int as isize) = 'A' as i32
                            as ::core::ffi::c_char;
                        write = write.offset(6 as ::core::ffi::c_int as isize);
                    }
                } else {
                    *write.offset(0 as ::core::ffi::c_int as isize) = '%' as i32
                        as ::core::ffi::c_char;
                    *write.offset(1 as ::core::ffi::c_int as isize) = '0' as i32
                        as ::core::ffi::c_char;
                    *write.offset(2 as ::core::ffi::c_int as isize) = 'A' as i32
                        as ::core::ffi::c_char;
                    write = write.offset(3 as ::core::ffi::c_int as isize);
                }
                prevWasCr = URI_FALSE as UriBool;
            }
            13 => {
                if php_zend_type_core::value_is_nonzero(normalizeBreaks) {
                    *write.offset(0 as ::core::ffi::c_int as isize) = '%' as i32
                        as ::core::ffi::c_char;
                    *write.offset(1 as ::core::ffi::c_int as isize) = '0' as i32
                        as ::core::ffi::c_char;
                    *write.offset(2 as ::core::ffi::c_int as isize) = 'D' as i32
                        as ::core::ffi::c_char;
                    *write.offset(3 as ::core::ffi::c_int as isize) = '%' as i32
                        as ::core::ffi::c_char;
                    *write.offset(4 as ::core::ffi::c_int as isize) = '0' as i32
                        as ::core::ffi::c_char;
                    *write.offset(5 as ::core::ffi::c_int as isize) = 'A' as i32
                        as ::core::ffi::c_char;
                    write = write.offset(6 as ::core::ffi::c_int as isize);
                } else {
                    *write.offset(0 as ::core::ffi::c_int as isize) = '%' as i32
                        as ::core::ffi::c_char;
                    *write.offset(1 as ::core::ffi::c_int as isize) = '0' as i32
                        as ::core::ffi::c_char;
                    *write.offset(2 as ::core::ffi::c_int as isize) = 'D' as i32
                        as ::core::ffi::c_char;
                    write = write.offset(3 as ::core::ffi::c_int as isize);
                }
                prevWasCr = URI_TRUE as UriBool;
            }
            _ => {
                let code: ::core::ffi::c_uchar = *read
                    .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar;
                *write.offset(0 as ::core::ffi::c_int as isize) = '%' as i32
                    as ::core::ffi::c_char;
                *write.offset(1 as ::core::ffi::c_int as isize) = uriHexToLetterExA(
                    (code as ::core::ffi::c_int >> 4 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint,
                    URI_TRUE,
                );
                *write.offset(2 as ::core::ffi::c_int as isize) = uriHexToLetterExA(
                    (code as ::core::ffi::c_int & 0xf as ::core::ffi::c_int)
                        as ::core::ffi::c_uint,
                    URI_TRUE,
                );
                write = write.offset(3 as ::core::ffi::c_int as isize);
                prevWasCr = URI_FALSE as UriBool;
            }
        }
        read = read.offset(1);
    };
}
#[no_mangle]
pub unsafe extern "C" fn uriUnescapeInPlaceA(
    mut inout: *mut ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    return uriUnescapeInPlaceExA(inout, URI_FALSE, URI_BR_DONT_TOUCH);
}
#[no_mangle]
pub unsafe extern "C" fn uriUnescapeInPlaceExA(
    mut inout: *mut ::core::ffi::c_char,
    mut plusToSpace: UriBool,
    mut breakConversion: UriBreakConversion,
) -> *const ::core::ffi::c_char {
    let mut read: *mut ::core::ffi::c_char = inout;
    let mut write: *mut ::core::ffi::c_char = inout;
    let mut prevWasCr: UriBool = URI_FALSE;
    if php_zend_type_core::ptr_is_absent(inout.is_null()) {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    loop {
        match *read.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int {
            0 => {
                if read > write {
                    *write.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as ::core::ffi::c_char;
                }
                return write;
            }
            37 => {
                match *read.offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                {
                    48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98 | 99 | 100
                    | 101 | 102 | 65 | 66 | 67 | 68 | 69 | 70 => {
                        match *read.offset(2 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int
                        {
                            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98
                            | 99 | 100 | 101 | 102 | 65 | 66 | 67 | 68 | 69 | 70 => {
                                let left: ::core::ffi::c_uchar = uriHexdigToIntA(
                                    *read.offset(1 as ::core::ffi::c_int as isize),
                                ) as ::core::ffi::c_uchar;
                                let right: ::core::ffi::c_uchar = uriHexdigToIntA(
                                    *read.offset(2 as ::core::ffi::c_int as isize),
                                ) as ::core::ffi::c_uchar;
                                let code: ::core::ffi::c_int = 16 as ::core::ffi::c_int
                                    * left as ::core::ffi::c_int + right as ::core::ffi::c_int;
                                match code {
                                    10 => {
                                        match breakConversion as ::core::ffi::c_uint {
                                            0 => {
                                                if php_zend_type_core::value_is_zero(prevWasCr) {
                                                    *write.offset(0 as ::core::ffi::c_int as isize) = 10
                                                        as ::core::ffi::c_int as ::core::ffi::c_char;
                                                    write = write.offset(1);
                                                }
                                            }
                                            1 => {
                                                if php_zend_type_core::value_is_zero(prevWasCr) {
                                                    *write.offset(0 as ::core::ffi::c_int as isize) = 13
                                                        as ::core::ffi::c_int as ::core::ffi::c_char;
                                                    *write.offset(1 as ::core::ffi::c_int as isize) = 10
                                                        as ::core::ffi::c_int as ::core::ffi::c_char;
                                                    write = write.offset(2 as ::core::ffi::c_int as isize);
                                                }
                                            }
                                            2 => {
                                                if php_zend_type_core::value_is_zero(prevWasCr) {
                                                    *write.offset(0 as ::core::ffi::c_int as isize) = 13
                                                        as ::core::ffi::c_int as ::core::ffi::c_char;
                                                    write = write.offset(1);
                                                }
                                            }
                                            3 | _ => {
                                                *write.offset(0 as ::core::ffi::c_int as isize) = 10
                                                    as ::core::ffi::c_int as ::core::ffi::c_char;
                                                write = write.offset(1);
                                            }
                                        }
                                        prevWasCr = URI_FALSE as UriBool;
                                    }
                                    13 => {
                                        match breakConversion as ::core::ffi::c_uint {
                                            0 => {
                                                *write.offset(0 as ::core::ffi::c_int as isize) = 10
                                                    as ::core::ffi::c_int as ::core::ffi::c_char;
                                                write = write.offset(1);
                                            }
                                            1 => {
                                                *write.offset(0 as ::core::ffi::c_int as isize) = 13
                                                    as ::core::ffi::c_int as ::core::ffi::c_char;
                                                *write.offset(1 as ::core::ffi::c_int as isize) = 10
                                                    as ::core::ffi::c_int as ::core::ffi::c_char;
                                                write = write.offset(2 as ::core::ffi::c_int as isize);
                                            }
                                            2 => {
                                                *write.offset(0 as ::core::ffi::c_int as isize) = 13
                                                    as ::core::ffi::c_int as ::core::ffi::c_char;
                                                write = write.offset(1);
                                            }
                                            3 | _ => {
                                                *write.offset(0 as ::core::ffi::c_int as isize) = 13
                                                    as ::core::ffi::c_int as ::core::ffi::c_char;
                                                write = write.offset(1);
                                            }
                                        }
                                        prevWasCr = URI_TRUE as UriBool;
                                    }
                                    _ => {
                                        *write.offset(0 as ::core::ffi::c_int as isize) = code
                                            as ::core::ffi::c_char;
                                        write = write.offset(1);
                                        prevWasCr = URI_FALSE as UriBool;
                                    }
                                }
                                read = read.offset(3 as ::core::ffi::c_int as isize);
                            }
                            _ => {
                                if read > write {
                                    *write.offset(0 as ::core::ffi::c_int as isize) = *read
                                        .offset(0 as ::core::ffi::c_int as isize);
                                    *write.offset(1 as ::core::ffi::c_int as isize) = *read
                                        .offset(1 as ::core::ffi::c_int as isize);
                                }
                                read = read.offset(2 as ::core::ffi::c_int as isize);
                                write = write.offset(2 as ::core::ffi::c_int as isize);
                                prevWasCr = URI_FALSE as UriBool;
                            }
                        }
                    }
                    _ => {
                        if read > write {
                            *write.offset(0 as ::core::ffi::c_int as isize) = *read
                                .offset(0 as ::core::ffi::c_int as isize);
                        }
                        read = read.offset(1);
                        write = write.offset(1);
                        prevWasCr = URI_FALSE as UriBool;
                    }
                }
            }
            43 => {
                if php_zend_type_core::value_is_nonzero(plusToSpace) {
                    *write.offset(0 as ::core::ffi::c_int as isize) = ' ' as i32
                        as ::core::ffi::c_char;
                } else if read > write {
                    *write.offset(0 as ::core::ffi::c_int as isize) = *read
                        .offset(0 as ::core::ffi::c_int as isize);
                }
                read = read.offset(1);
                write = write.offset(1);
                prevWasCr = URI_FALSE as UriBool;
            }
            _ => {
                if read > write {
                    *write.offset(0 as ::core::ffi::c_int as isize) = *read
                        .offset(0 as ::core::ffi::c_int as isize);
                }
                read = read.offset(1);
                write = write.offset(1);
                prevWasCr = URI_FALSE as UriBool;
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn uriEscapeW(
    mut in_0: *const wchar_t,
    mut out: *mut wchar_t,
    mut spaceToPlus: UriBool,
    mut normalizeBreaks: UriBool,
) -> *mut wchar_t {
    return uriEscapeExW(
        in_0,
        ::core::ptr::null::<wchar_t>(),
        out,
        spaceToPlus,
        normalizeBreaks,
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriEscapeExW(
    mut inFirst: *const wchar_t,
    mut inAfterLast: *const wchar_t,
    mut out: *mut wchar_t,
    mut spaceToPlus: UriBool,
    mut normalizeBreaks: UriBool,
) -> *mut wchar_t {
    let mut read: *const wchar_t = inFirst;
    let mut write: *mut wchar_t = out;
    let mut prevWasCr: UriBool = URI_FALSE;
    if php_zend_type_core::ptr_is_absent(out.is_null()) || inFirst == out as *const wchar_t {
        return ::core::ptr::null_mut::<wchar_t>()
    } else if php_zend_type_core::ptr_is_absent(inFirst.is_null()) {
        if php_zend_type_core::ptr_is_present(out.is_null()) {
            *out.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as wchar_t;
        }
        return out;
    }
    loop {
        if php_zend_type_core::ptr_is_present(inAfterLast.is_null()) && read >= inAfterLast {
            *write.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as wchar_t;
            return write;
        }
        match *read.offset(0 as ::core::ffi::c_int as isize) {
            0 => {
                *write.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as wchar_t;
                return write;
            }
            32 => {
                if php_zend_type_core::value_is_nonzero(spaceToPlus) {
                    *write.offset(0 as ::core::ffi::c_int as isize) = '+' as i32
                        as wchar_t;
                    write = write.offset(1);
                } else {
                    *write.offset(0 as ::core::ffi::c_int as isize) = '%' as i32
                        as wchar_t;
                    *write.offset(1 as ::core::ffi::c_int as isize) = '2' as i32
                        as wchar_t;
                    *write.offset(2 as ::core::ffi::c_int as isize) = '0' as i32
                        as wchar_t;
                    write = write.offset(3 as ::core::ffi::c_int as isize);
                }
                prevWasCr = URI_FALSE as UriBool;
            }
            65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104
            | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111
            | 79 | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118
            | 86 | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52
            | 53 | 54 | 55 | 56 | 57 | 45 | 46 | 95 | 126 => {
                *write.offset(0 as ::core::ffi::c_int as isize) = *read
                    .offset(0 as ::core::ffi::c_int as isize);
                write = write.offset(1);
                prevWasCr = URI_FALSE as UriBool;
            }
            10 => {
                if php_zend_type_core::value_is_nonzero(normalizeBreaks) {
                    if php_zend_type_core::value_is_zero(prevWasCr) {
                        *write.offset(0 as ::core::ffi::c_int as isize) = '%' as i32
                            as wchar_t;
                        *write.offset(1 as ::core::ffi::c_int as isize) = '0' as i32
                            as wchar_t;
                        *write.offset(2 as ::core::ffi::c_int as isize) = 'D' as i32
                            as wchar_t;
                        *write.offset(3 as ::core::ffi::c_int as isize) = '%' as i32
                            as wchar_t;
                        *write.offset(4 as ::core::ffi::c_int as isize) = '0' as i32
                            as wchar_t;
                        *write.offset(5 as ::core::ffi::c_int as isize) = 'A' as i32
                            as wchar_t;
                        write = write.offset(6 as ::core::ffi::c_int as isize);
                    }
                } else {
                    *write.offset(0 as ::core::ffi::c_int as isize) = '%' as i32
                        as wchar_t;
                    *write.offset(1 as ::core::ffi::c_int as isize) = '0' as i32
                        as wchar_t;
                    *write.offset(2 as ::core::ffi::c_int as isize) = 'A' as i32
                        as wchar_t;
                    write = write.offset(3 as ::core::ffi::c_int as isize);
                }
                prevWasCr = URI_FALSE as UriBool;
            }
            13 => {
                if php_zend_type_core::value_is_nonzero(normalizeBreaks) {
                    *write.offset(0 as ::core::ffi::c_int as isize) = '%' as i32
                        as wchar_t;
                    *write.offset(1 as ::core::ffi::c_int as isize) = '0' as i32
                        as wchar_t;
                    *write.offset(2 as ::core::ffi::c_int as isize) = 'D' as i32
                        as wchar_t;
                    *write.offset(3 as ::core::ffi::c_int as isize) = '%' as i32
                        as wchar_t;
                    *write.offset(4 as ::core::ffi::c_int as isize) = '0' as i32
                        as wchar_t;
                    *write.offset(5 as ::core::ffi::c_int as isize) = 'A' as i32
                        as wchar_t;
                    write = write.offset(6 as ::core::ffi::c_int as isize);
                } else {
                    *write.offset(0 as ::core::ffi::c_int as isize) = '%' as i32
                        as wchar_t;
                    *write.offset(1 as ::core::ffi::c_int as isize) = '0' as i32
                        as wchar_t;
                    *write.offset(2 as ::core::ffi::c_int as isize) = 'D' as i32
                        as wchar_t;
                    write = write.offset(3 as ::core::ffi::c_int as isize);
                }
                prevWasCr = URI_TRUE as UriBool;
            }
            _ => {
                let code: ::core::ffi::c_uchar = *read
                    .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar;
                *write.offset(0 as ::core::ffi::c_int as isize) = '%' as i32 as wchar_t;
                *write.offset(1 as ::core::ffi::c_int as isize) = uriHexToLetterExW(
                    (code as ::core::ffi::c_int >> 4 as ::core::ffi::c_int)
                        as ::core::ffi::c_uint,
                    URI_TRUE,
                );
                *write.offset(2 as ::core::ffi::c_int as isize) = uriHexToLetterExW(
                    (code as ::core::ffi::c_int & 0xf as ::core::ffi::c_int)
                        as ::core::ffi::c_uint,
                    URI_TRUE,
                );
                write = write.offset(3 as ::core::ffi::c_int as isize);
                prevWasCr = URI_FALSE as UriBool;
            }
        }
        read = read.offset(1);
    };
}
#[no_mangle]
pub unsafe extern "C" fn uriUnescapeInPlaceW(mut inout: *mut wchar_t) -> *const wchar_t {
    return uriUnescapeInPlaceExW(inout, URI_FALSE, URI_BR_DONT_TOUCH);
}
#[no_mangle]
pub unsafe extern "C" fn uriUnescapeInPlaceExW(
    mut inout: *mut wchar_t,
    mut plusToSpace: UriBool,
    mut breakConversion: UriBreakConversion,
) -> *const wchar_t {
    let mut read: *mut wchar_t = inout;
    let mut write: *mut wchar_t = inout;
    let mut prevWasCr: UriBool = URI_FALSE;
    if php_zend_type_core::ptr_is_absent(inout.is_null()) {
        return ::core::ptr::null::<wchar_t>();
    }
    loop {
        match *read.offset(0 as ::core::ffi::c_int as isize) {
            0 => {
                if read > write {
                    *write.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as wchar_t;
                }
                return write;
            }
            37 => {
                match *read.offset(1 as ::core::ffi::c_int as isize) {
                    48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98 | 99 | 100
                    | 101 | 102 | 65 | 66 | 67 | 68 | 69 | 70 => {
                        match *read.offset(2 as ::core::ffi::c_int as isize) {
                            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98
                            | 99 | 100 | 101 | 102 | 65 | 66 | 67 | 68 | 69 | 70 => {
                                let left: ::core::ffi::c_uchar = uriHexdigToIntW(
                                    *read.offset(1 as ::core::ffi::c_int as isize),
                                ) as ::core::ffi::c_uchar;
                                let right: ::core::ffi::c_uchar = uriHexdigToIntW(
                                    *read.offset(2 as ::core::ffi::c_int as isize),
                                ) as ::core::ffi::c_uchar;
                                let code: ::core::ffi::c_int = 16 as ::core::ffi::c_int
                                    * left as ::core::ffi::c_int + right as ::core::ffi::c_int;
                                match code {
                                    10 => {
                                        match breakConversion as ::core::ffi::c_uint {
                                            0 => {
                                                if php_zend_type_core::value_is_zero(prevWasCr) {
                                                    *write.offset(0 as ::core::ffi::c_int as isize) = 10
                                                        as ::core::ffi::c_int as wchar_t;
                                                    write = write.offset(1);
                                                }
                                            }
                                            1 => {
                                                if php_zend_type_core::value_is_zero(prevWasCr) {
                                                    *write.offset(0 as ::core::ffi::c_int as isize) = 13
                                                        as ::core::ffi::c_int as wchar_t;
                                                    *write.offset(1 as ::core::ffi::c_int as isize) = 10
                                                        as ::core::ffi::c_int as wchar_t;
                                                    write = write.offset(2 as ::core::ffi::c_int as isize);
                                                }
                                            }
                                            2 => {
                                                if php_zend_type_core::value_is_zero(prevWasCr) {
                                                    *write.offset(0 as ::core::ffi::c_int as isize) = 13
                                                        as ::core::ffi::c_int as wchar_t;
                                                    write = write.offset(1);
                                                }
                                            }
                                            3 | _ => {
                                                *write.offset(0 as ::core::ffi::c_int as isize) = 10
                                                    as ::core::ffi::c_int as wchar_t;
                                                write = write.offset(1);
                                            }
                                        }
                                        prevWasCr = URI_FALSE as UriBool;
                                    }
                                    13 => {
                                        match breakConversion as ::core::ffi::c_uint {
                                            0 => {
                                                *write.offset(0 as ::core::ffi::c_int as isize) = 10
                                                    as ::core::ffi::c_int as wchar_t;
                                                write = write.offset(1);
                                            }
                                            1 => {
                                                *write.offset(0 as ::core::ffi::c_int as isize) = 13
                                                    as ::core::ffi::c_int as wchar_t;
                                                *write.offset(1 as ::core::ffi::c_int as isize) = 10
                                                    as ::core::ffi::c_int as wchar_t;
                                                write = write.offset(2 as ::core::ffi::c_int as isize);
                                            }
                                            2 => {
                                                *write.offset(0 as ::core::ffi::c_int as isize) = 13
                                                    as ::core::ffi::c_int as wchar_t;
                                                write = write.offset(1);
                                            }
                                            3 | _ => {
                                                *write.offset(0 as ::core::ffi::c_int as isize) = 13
                                                    as ::core::ffi::c_int as wchar_t;
                                                write = write.offset(1);
                                            }
                                        }
                                        prevWasCr = URI_TRUE as UriBool;
                                    }
                                    _ => {
                                        *write.offset(0 as ::core::ffi::c_int as isize) = code
                                            as wchar_t;
                                        write = write.offset(1);
                                        prevWasCr = URI_FALSE as UriBool;
                                    }
                                }
                                read = read.offset(3 as ::core::ffi::c_int as isize);
                            }
                            _ => {
                                if read > write {
                                    *write.offset(0 as ::core::ffi::c_int as isize) = *read
                                        .offset(0 as ::core::ffi::c_int as isize);
                                    *write.offset(1 as ::core::ffi::c_int as isize) = *read
                                        .offset(1 as ::core::ffi::c_int as isize);
                                }
                                read = read.offset(2 as ::core::ffi::c_int as isize);
                                write = write.offset(2 as ::core::ffi::c_int as isize);
                                prevWasCr = URI_FALSE as UriBool;
                            }
                        }
                    }
                    _ => {
                        if read > write {
                            *write.offset(0 as ::core::ffi::c_int as isize) = *read
                                .offset(0 as ::core::ffi::c_int as isize);
                        }
                        read = read.offset(1);
                        write = write.offset(1);
                        prevWasCr = URI_FALSE as UriBool;
                    }
                }
            }
            43 => {
                if php_zend_type_core::value_is_nonzero(plusToSpace) {
                    *write.offset(0 as ::core::ffi::c_int as isize) = ' ' as i32
                        as wchar_t;
                } else if read > write {
                    *write.offset(0 as ::core::ffi::c_int as isize) = *read
                        .offset(0 as ::core::ffi::c_int as isize);
                }
                read = read.offset(1);
                write = write.offset(1);
                prevWasCr = URI_FALSE as UriBool;
            }
            _ => {
                if read > write {
                    *write.offset(0 as ::core::ffi::c_int as isize) = *read
                        .offset(0 as ::core::ffi::c_int as isize);
                }
                read = read.offset(1);
                write = write.offset(1);
                prevWasCr = URI_FALSE as UriBool;
            }
        }
    };
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
