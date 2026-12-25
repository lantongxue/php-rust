extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn uriHasHostA(uri: *const UriUriA) -> UriBool;
    fn uriHasHostW(uri: *const UriUriW) -> UriBool;
    fn uriHexToLetterExA(
        value: ::core::ffi::c_uint,
        uppercase: UriBool,
    ) -> ::core::ffi::c_char;
    fn uriHexToLetterExW(value: ::core::ffi::c_uint, uppercase: UriBool) -> wchar_t;
}
pub type UriBool = ::core::ffi::c_int;
pub type size_t = usize;
pub type wchar_t = i32;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriIp4Struct {
    pub data: [::core::ffi::c_uchar; 4],
}
pub type UriIp4 = UriIp4Struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriIp6Struct {
    pub data: [::core::ffi::c_uchar; 16],
}
pub type UriIp6 = UriIp6Struct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriTextRangeStructA {
    pub first: *const ::core::ffi::c_char,
    pub afterLast: *const ::core::ffi::c_char,
}
pub type UriTextRangeA = UriTextRangeStructA;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriPathSegmentStructA {
    pub text: UriTextRangeA,
    pub next: *mut UriPathSegmentStructA,
    pub reserved: *mut ::core::ffi::c_void,
}
pub type UriPathSegmentA = UriPathSegmentStructA;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriHostDataStructA {
    pub ip4: *mut UriIp4,
    pub ip6: *mut UriIp6,
    pub ipFuture: UriTextRangeA,
}
pub type UriHostDataA = UriHostDataStructA;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriUriStructA {
    pub scheme: UriTextRangeA,
    pub userInfo: UriTextRangeA,
    pub hostText: UriTextRangeA,
    pub hostData: UriHostDataA,
    pub portText: UriTextRangeA,
    pub pathHead: *mut UriPathSegmentA,
    pub pathTail: *mut UriPathSegmentA,
    pub query: UriTextRangeA,
    pub fragment: UriTextRangeA,
    pub absolutePath: UriBool,
    pub owner: UriBool,
    pub reserved: *mut ::core::ffi::c_void,
}
pub type UriUriA = UriUriStructA;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriTextRangeStructW {
    pub first: *const wchar_t,
    pub afterLast: *const wchar_t,
}
pub type UriTextRangeW = UriTextRangeStructW;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriPathSegmentStructW {
    pub text: UriTextRangeW,
    pub next: *mut UriPathSegmentStructW,
    pub reserved: *mut ::core::ffi::c_void,
}
pub type UriPathSegmentW = UriPathSegmentStructW;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriHostDataStructW {
    pub ip4: *mut UriIp4,
    pub ip6: *mut UriIp6,
    pub ipFuture: UriTextRangeW,
}
pub type UriHostDataW = UriHostDataStructW;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriUriStructW {
    pub scheme: UriTextRangeW,
    pub userInfo: UriTextRangeW,
    pub hostText: UriTextRangeW,
    pub hostData: UriHostDataW,
    pub portText: UriTextRangeW,
    pub pathHead: *mut UriPathSegmentW,
    pub pathTail: *mut UriPathSegmentW,
    pub query: UriTextRangeW,
    pub fragment: UriTextRangeW,
    pub absolutePath: UriBool,
    pub owner: UriBool,
    pub reserved: *mut ::core::ffi::c_void,
}
pub type UriUriW = UriUriStructW;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const URI_FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URI_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URI_ERROR_NULL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const URI_ERROR_OUTPUT_TOO_LARGE: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const URI_ERROR_TOSTRING_TOO_LONG: ::core::ffi::c_int = URI_ERROR_OUTPUT_TOO_LARGE;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const SIZE_MAX: usize = usize::MAX;
#[no_mangle]
pub unsafe extern "C" fn uriToStringCharsRequiredA(
    mut uri: *const UriUriA,
    mut charsRequired: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let MAX_CHARS: ::core::ffi::c_int = (-(1 as ::core::ffi::c_int)
        as ::core::ffi::c_uint >> 1 as ::core::ffi::c_int) as ::core::ffi::c_int;
    return uriToStringEngineA(
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        uri,
        MAX_CHARS,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        charsRequired,
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriToStringA(
    mut dest: *mut ::core::ffi::c_char,
    mut uri: *const UriUriA,
    mut maxChars: ::core::ffi::c_int,
    mut charsWritten: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return uriToStringEngineA(
        dest,
        uri,
        maxChars,
        charsWritten,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
}
#[inline]
unsafe extern "C" fn uriToStringEngineA(
    mut dest: *mut ::core::ffi::c_char,
    mut uri: *const UriUriA,
    mut maxChars: ::core::ffi::c_int,
    mut charsWritten: *mut ::core::ffi::c_int,
    mut charsRequired: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut written: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_absent(uri.is_null()) || php_zend_type_core::ptr_is_absent(dest.is_null()) && php_zend_type_core::ptr_is_absent(charsRequired.is_null()) {
        if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
            *charsWritten = 0 as ::core::ffi::c_int;
        }
        return URI_ERROR_NULL;
    }
    if maxChars < 1 as ::core::ffi::c_int {
        if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
            *charsWritten = 0 as ::core::ffi::c_int;
        }
        return URI_ERROR_TOSTRING_TOO_LONG;
    }
    maxChars -= 1;
    if php_zend_type_core::ptr_is_present(dest.is_null()) {
        *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
            as ::core::ffi::c_char;
    } else {
        *charsRequired = 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present((*uri).scheme.first.is_null()) {
        let charsToWrite: size_t = (*uri)
            .scheme
            .afterLast
            .offset_from((*uri).scheme.first) as ::core::ffi::c_long as size_t;
        if php_zend_type_core::ptr_is_present(dest.is_null()) {
            if charsToWrite > (INT_MAX as size_t).wrapping_sub(written as size_t) {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            if (written as size_t).wrapping_add(charsToWrite) <= maxChars as size_t {
                if charsToWrite
                    > (SIZE_MAX as usize)
                        .wrapping_div(
                            ::core::mem::size_of::<::core::ffi::c_char>() as usize,
                        )
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                memcpy(
                    dest.offset(written as isize) as *mut ::core::ffi::c_void,
                    (*uri).scheme.first as *const ::core::ffi::c_void,
                    charsToWrite
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                        ),
                );
                written = (written as size_t).wrapping_add(charsToWrite)
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            } else {
                *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                    as ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                    *charsWritten = 0 as ::core::ffi::c_int;
                }
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
        } else {
            if charsToWrite > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
            {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            *charsRequired = (*charsRequired as size_t).wrapping_add(charsToWrite)
                as ::core::ffi::c_int as ::core::ffi::c_int;
        }
        if php_zend_type_core::ptr_is_present(dest.is_null()) {
            if written + 1 as ::core::ffi::c_int <= maxChars {
                memcpy(
                    dest.offset(written as isize) as *mut ::core::ffi::c_void,
                    b":\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    (1 as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                        ),
                );
                written += 1 as ::core::ffi::c_int;
            } else {
                *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                    as ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                    *charsWritten = 0 as ::core::ffi::c_int;
                }
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
        } else {
            if 1 as size_t > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t) {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            *charsRequired += 1 as ::core::ffi::c_int;
        }
    }
    if uriHasHostA(uri) != 0 {
        if php_zend_type_core::ptr_is_present(dest.is_null()) {
            if written + 2 as ::core::ffi::c_int <= maxChars {
                memcpy(
                    dest.offset(written as isize) as *mut ::core::ffi::c_void,
                    b"//\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    (2 as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                        ),
                );
                written += 2 as ::core::ffi::c_int;
            } else {
                *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                    as ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                    *charsWritten = 0 as ::core::ffi::c_int;
                }
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
        } else {
            if 2 as size_t > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t) {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            *charsRequired += 2 as ::core::ffi::c_int;
        }
        if php_zend_type_core::ptr_is_present((*uri).userInfo.first.is_null()) {
            let charsToWrite_0: size_t = (*uri)
                .userInfo
                .afterLast
                .offset_from((*uri).userInfo.first) as ::core::ffi::c_long as size_t;
            if php_zend_type_core::ptr_is_present(dest.is_null()) {
                if charsToWrite_0 > (INT_MAX as size_t).wrapping_sub(written as size_t) {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                if (written as size_t).wrapping_add(charsToWrite_0) <= maxChars as size_t
                {
                    if charsToWrite_0
                        > (SIZE_MAX as usize)
                            .wrapping_div(
                                ::core::mem::size_of::<::core::ffi::c_char>() as usize,
                            )
                    {
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        (*uri).userInfo.first as *const ::core::ffi::c_void,
                        charsToWrite_0
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                            ),
                    );
                    written = (written as size_t).wrapping_add(charsToWrite_0)
                        as ::core::ffi::c_int as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as ::core::ffi::c_char;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                if written + 1 as ::core::ffi::c_int <= maxChars {
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        b"@\0" as *const u8 as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        (1 as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                            ),
                    );
                    written += 1 as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as ::core::ffi::c_char;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
            } else {
                if charsToWrite_0 > (INT_MAX as size_t).wrapping_sub(1 as size_t)
                    || charsToWrite_0.wrapping_add(1 as size_t)
                        > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                *charsRequired = (*charsRequired as size_t)
                    .wrapping_add(charsToWrite_0.wrapping_add(1 as size_t))
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            }
        }
        if php_zend_type_core::ptr_is_present((*uri).hostData.ip4.is_null()) {
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while i < 4 as ::core::ffi::c_int {
                let value: ::core::ffi::c_uchar = (*(*uri).hostData.ip4)
                    .data[i as usize];
                let charsToWrite_1: ::core::ffi::c_int = if value as ::core::ffi::c_int
                    > 99 as ::core::ffi::c_int
                {
                    3 as ::core::ffi::c_int
                } else if value as ::core::ffi::c_int > 9 as ::core::ffi::c_int {
                    2 as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                };
                if php_zend_type_core::ptr_is_present(dest.is_null()) {
                    if written + charsToWrite_1 <= maxChars {
                        let mut text: [::core::ffi::c_char; 4] = [0; 4];
                        if value as ::core::ffi::c_int > 99 as ::core::ffi::c_int {
                            text[0 as ::core::ffi::c_int as usize] = ('0' as i32
                                + value as ::core::ffi::c_int / 100 as ::core::ffi::c_int)
                                as ::core::ffi::c_char;
                            text[1 as ::core::ffi::c_int as usize] = ('0' as i32
                                + value as ::core::ffi::c_int % 100 as ::core::ffi::c_int
                                    / 10 as ::core::ffi::c_int) as ::core::ffi::c_char;
                            text[2 as ::core::ffi::c_int as usize] = ('0' as i32
                                + value as ::core::ffi::c_int % 10 as ::core::ffi::c_int)
                                as ::core::ffi::c_char;
                        } else if value as ::core::ffi::c_int > 9 as ::core::ffi::c_int {
                            text[0 as ::core::ffi::c_int as usize] = ('0' as i32
                                + value as ::core::ffi::c_int / 10 as ::core::ffi::c_int)
                                as ::core::ffi::c_char;
                            text[1 as ::core::ffi::c_int as usize] = ('0' as i32
                                + value as ::core::ffi::c_int % 10 as ::core::ffi::c_int)
                                as ::core::ffi::c_char;
                        } else {
                            text[0 as ::core::ffi::c_int as usize] = ('0' as i32
                                + value as ::core::ffi::c_int) as ::core::ffi::c_char;
                        }
                        text[charsToWrite_1 as usize] = '\0' as i32
                            as ::core::ffi::c_char;
                        memcpy(
                            dest.offset(written as isize) as *mut ::core::ffi::c_void,
                            &raw mut text as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            (charsToWrite_1 as size_t)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                                ),
                        );
                        written += charsToWrite_1;
                    } else {
                        *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                            as ::core::ffi::c_char;
                        if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                            *charsWritten = 0 as ::core::ffi::c_int;
                        }
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                    if i < 3 as ::core::ffi::c_int {
                        if written + 1 as ::core::ffi::c_int <= maxChars {
                            memcpy(
                                dest.offset(written as isize) as *mut ::core::ffi::c_void,
                                b".\0" as *const u8 as *const ::core::ffi::c_char
                                    as *const ::core::ffi::c_void,
                                (1 as size_t)
                                    .wrapping_mul(
                                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                                    ),
                            );
                            written += 1 as ::core::ffi::c_int;
                        } else {
                            *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                                as ::core::ffi::c_char;
                            if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                                *charsWritten = 0 as ::core::ffi::c_int;
                            }
                            return URI_ERROR_TOSTRING_TOO_LONG;
                        }
                    }
                } else {
                    let extra: ::core::ffi::c_int = if i == 3 as ::core::ffi::c_int {
                        0 as ::core::ffi::c_int
                    } else {
                        1 as ::core::ffi::c_int
                    };
                    if charsToWrite_1 > INT_MAX - extra
                        || charsToWrite_1 + extra > INT_MAX - *charsRequired
                    {
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                    *charsRequired += charsToWrite_1 + extra;
                }
                i += 1;
            }
        } else if php_zend_type_core::ptr_is_present((*uri).hostData.ip6.is_null()) {
            let mut i_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            if php_zend_type_core::ptr_is_present(dest.is_null()) {
                if written + 1 as ::core::ffi::c_int <= maxChars {
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        b"[\0" as *const u8 as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        (1 as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                            ),
                    );
                    written += 1 as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as ::core::ffi::c_char;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
            } else {
                if 1 as size_t
                    > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                *charsRequired += 1 as ::core::ffi::c_int;
            }
            while i_0 < 16 as ::core::ffi::c_int {
                let value_0: ::core::ffi::c_uchar = (*(*uri).hostData.ip6)
                    .data[i_0 as usize];
                if php_zend_type_core::ptr_is_present(dest.is_null()) {
                    if written + 2 as ::core::ffi::c_int <= maxChars {
                        let mut text_0: [::core::ffi::c_char; 3] = [0; 3];
                        text_0[0 as ::core::ffi::c_int as usize] = uriHexToLetterExA(
                            (value_0 as ::core::ffi::c_int / 16 as ::core::ffi::c_int)
                                as ::core::ffi::c_uint,
                            URI_FALSE,
                        );
                        text_0[1 as ::core::ffi::c_int as usize] = uriHexToLetterExA(
                            (value_0 as ::core::ffi::c_int % 16 as ::core::ffi::c_int)
                                as ::core::ffi::c_uint,
                            URI_FALSE,
                        );
                        text_0[2 as ::core::ffi::c_int as usize] = '\0' as i32
                            as ::core::ffi::c_char;
                        memcpy(
                            dest.offset(written as isize) as *mut ::core::ffi::c_void,
                            &raw mut text_0 as *mut ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            (2 as size_t)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                                ),
                        );
                        written += 2 as ::core::ffi::c_int;
                    } else {
                        *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                            as ::core::ffi::c_char;
                        if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                            *charsWritten = 0 as ::core::ffi::c_int;
                        }
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                } else {
                    if 2 as size_t
                        > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                    {
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                    *charsRequired += 2 as ::core::ffi::c_int;
                }
                if i_0 & 1 as ::core::ffi::c_int == 1 as ::core::ffi::c_int
                    && i_0 < 15 as ::core::ffi::c_int
                {
                    if php_zend_type_core::ptr_is_present(dest.is_null()) {
                        if written + 1 as ::core::ffi::c_int <= maxChars {
                            memcpy(
                                dest.offset(written as isize) as *mut ::core::ffi::c_void,
                                b":\0" as *const u8 as *const ::core::ffi::c_char
                                    as *const ::core::ffi::c_void,
                                (1 as size_t)
                                    .wrapping_mul(
                                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                                    ),
                            );
                            written += 1 as ::core::ffi::c_int;
                        } else {
                            *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                                as ::core::ffi::c_char;
                            if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                                *charsWritten = 0 as ::core::ffi::c_int;
                            }
                            return URI_ERROR_TOSTRING_TOO_LONG;
                        }
                    } else {
                        if 1 as size_t
                            > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                        {
                            return URI_ERROR_TOSTRING_TOO_LONG;
                        }
                        *charsRequired += 1 as ::core::ffi::c_int;
                    }
                }
                i_0 += 1;
            }
            if php_zend_type_core::ptr_is_present(dest.is_null()) {
                if written + 1 as ::core::ffi::c_int <= maxChars {
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        b"]\0" as *const u8 as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        (1 as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                            ),
                    );
                    written += 1 as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as ::core::ffi::c_char;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
            } else {
                if 1 as size_t
                    > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                *charsRequired += 1 as ::core::ffi::c_int;
            }
        } else if php_zend_type_core::ptr_is_present((*uri).hostData.ipFuture.first.is_null()) {
            let charsToWrite_2: size_t = (*uri)
                .hostData
                .ipFuture
                .afterLast
                .offset_from((*uri).hostData.ipFuture.first) as ::core::ffi::c_long
                as size_t;
            if php_zend_type_core::ptr_is_present(dest.is_null()) {
                if written + 1 as ::core::ffi::c_int <= maxChars {
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        b"[\0" as *const u8 as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        (1 as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                            ),
                    );
                    written += 1 as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as ::core::ffi::c_char;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                if charsToWrite_2 > (INT_MAX as size_t).wrapping_sub(written as size_t) {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                if (written as size_t).wrapping_add(charsToWrite_2) <= maxChars as size_t
                {
                    if charsToWrite_2
                        > (SIZE_MAX as usize)
                            .wrapping_div(
                                ::core::mem::size_of::<::core::ffi::c_char>() as usize,
                            )
                    {
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        (*uri).hostData.ipFuture.first as *const ::core::ffi::c_void,
                        charsToWrite_2
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                            ),
                    );
                    written = (written as size_t).wrapping_add(charsToWrite_2)
                        as ::core::ffi::c_int as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as ::core::ffi::c_char;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                if written + 1 as ::core::ffi::c_int <= maxChars {
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        b"]\0" as *const u8 as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        (1 as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                            ),
                    );
                    written += 1 as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as ::core::ffi::c_char;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
            } else {
                if charsToWrite_2
                    > (INT_MAX as size_t)
                        .wrapping_sub(1 as size_t)
                        .wrapping_sub(1 as size_t)
                    || (1 as size_t)
                        .wrapping_add(charsToWrite_2)
                        .wrapping_add(1 as size_t)
                        > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                *charsRequired = (*charsRequired as size_t)
                    .wrapping_add(
                        (1 as size_t)
                            .wrapping_add(charsToWrite_2)
                            .wrapping_add(1 as size_t),
                    ) as ::core::ffi::c_int as ::core::ffi::c_int;
            }
        } else if php_zend_type_core::ptr_is_present((*uri).hostText.first.is_null()) {
            let charsToWrite_3: size_t = (*uri)
                .hostText
                .afterLast
                .offset_from((*uri).hostText.first) as ::core::ffi::c_long as size_t;
            if php_zend_type_core::ptr_is_present(dest.is_null()) {
                if charsToWrite_3 > (INT_MAX as size_t).wrapping_sub(written as size_t) {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                if (written as size_t).wrapping_add(charsToWrite_3) <= maxChars as size_t
                {
                    if charsToWrite_3
                        > (SIZE_MAX as usize)
                            .wrapping_div(
                                ::core::mem::size_of::<::core::ffi::c_char>() as usize,
                            )
                    {
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        (*uri).hostText.first as *const ::core::ffi::c_void,
                        charsToWrite_3
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                            ),
                    );
                    written = (written as size_t).wrapping_add(charsToWrite_3)
                        as ::core::ffi::c_int as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as ::core::ffi::c_char;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
            } else {
                if charsToWrite_3
                    > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                *charsRequired = (*charsRequired as size_t).wrapping_add(charsToWrite_3)
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            }
        }
        if php_zend_type_core::ptr_is_present((*uri).portText.first.is_null()) {
            let charsToWrite_4: size_t = (*uri)
                .portText
                .afterLast
                .offset_from((*uri).portText.first) as ::core::ffi::c_long as size_t;
            if php_zend_type_core::ptr_is_present(dest.is_null()) {
                if written + 1 as ::core::ffi::c_int <= maxChars {
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        b":\0" as *const u8 as *const ::core::ffi::c_char
                            as *const ::core::ffi::c_void,
                        (1 as size_t)
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                            ),
                    );
                    written += 1 as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as ::core::ffi::c_char;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                if charsToWrite_4 > (INT_MAX as size_t).wrapping_sub(written as size_t) {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                if (written as size_t).wrapping_add(charsToWrite_4) <= maxChars as size_t
                {
                    if charsToWrite_4
                        > (SIZE_MAX as usize)
                            .wrapping_div(
                                ::core::mem::size_of::<::core::ffi::c_char>() as usize,
                            )
                    {
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        (*uri).portText.first as *const ::core::ffi::c_void,
                        charsToWrite_4
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                            ),
                    );
                    written = (written as size_t).wrapping_add(charsToWrite_4)
                        as ::core::ffi::c_int as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as ::core::ffi::c_char;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
            } else {
                if charsToWrite_4 > (INT_MAX as size_t).wrapping_sub(1 as size_t)
                    || (1 as size_t).wrapping_add(charsToWrite_4)
                        > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                *charsRequired = (*charsRequired as size_t)
                    .wrapping_add((1 as size_t).wrapping_add(charsToWrite_4))
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            }
        }
    }
    if php_zend_type_core::value_is_nonzero((*uri).absolutePath) || php_zend_type_core::ptr_is_present((*uri).pathHead.is_null()) && uriHasHostA(uri) != 0 {
        if php_zend_type_core::ptr_is_present(dest.is_null()) {
            if written + 1 as ::core::ffi::c_int <= maxChars {
                memcpy(
                    dest.offset(written as isize) as *mut ::core::ffi::c_void,
                    b"/\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    (1 as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                        ),
                );
                written += 1 as ::core::ffi::c_int;
            } else {
                *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                    as ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                    *charsWritten = 0 as ::core::ffi::c_int;
                }
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
        } else {
            if 1 as size_t > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t) {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            *charsRequired += 1 as ::core::ffi::c_int;
        }
    }
    if php_zend_type_core::ptr_is_present((*uri).pathHead.is_null()) {
        let mut walker: *mut UriPathSegmentA = (*uri).pathHead;
        loop {
            let charsToWrite_5: size_t = (*walker)
                .text
                .afterLast
                .offset_from((*walker).text.first) as ::core::ffi::c_long as size_t;
            if php_zend_type_core::ptr_is_present(dest.is_null()) {
                if charsToWrite_5 > (INT_MAX as size_t).wrapping_sub(written as size_t) {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                if (written as size_t).wrapping_add(charsToWrite_5) <= maxChars as size_t
                {
                    if charsToWrite_5
                        > (SIZE_MAX as usize)
                            .wrapping_div(
                                ::core::mem::size_of::<::core::ffi::c_char>() as usize,
                            )
                    {
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        (*walker).text.first as *const ::core::ffi::c_void,
                        charsToWrite_5
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                            ),
                    );
                    written = (written as size_t).wrapping_add(charsToWrite_5)
                        as ::core::ffi::c_int as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as ::core::ffi::c_char;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
            } else {
                if charsToWrite_5
                    > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                *charsRequired = (*charsRequired as size_t).wrapping_add(charsToWrite_5)
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            }
            if php_zend_type_core::ptr_is_present((*walker).next.is_null()) {
                if php_zend_type_core::ptr_is_present(dest.is_null()) {
                    if written + 1 as ::core::ffi::c_int <= maxChars {
                        memcpy(
                            dest.offset(written as isize) as *mut ::core::ffi::c_void,
                            b"/\0" as *const u8 as *const ::core::ffi::c_char
                                as *const ::core::ffi::c_void,
                            (1 as size_t)
                                .wrapping_mul(
                                    ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                                ),
                        );
                        written += 1 as ::core::ffi::c_int;
                    } else {
                        *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                            as ::core::ffi::c_char;
                        if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                            *charsWritten = 0 as ::core::ffi::c_int;
                        }
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                } else {
                    if 1 as size_t
                        > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                    {
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                    *charsRequired += 1 as ::core::ffi::c_int;
                }
            }
            walker = (*walker).next as *mut UriPathSegmentA;
            if php_zend_type_core::ptr_is_absent(walker.is_null()) {
                break;
            }
        }
    }
    if php_zend_type_core::ptr_is_present((*uri).query.first.is_null()) {
        if php_zend_type_core::ptr_is_present(dest.is_null()) {
            if written + 1 as ::core::ffi::c_int <= maxChars {
                memcpy(
                    dest.offset(written as isize) as *mut ::core::ffi::c_void,
                    b"?\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    (1 as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                        ),
                );
                written += 1 as ::core::ffi::c_int;
            } else {
                *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                    as ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                    *charsWritten = 0 as ::core::ffi::c_int;
                }
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
        } else {
            if 1 as size_t > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t) {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            *charsRequired += 1 as ::core::ffi::c_int;
        }
        let charsToWrite_6: size_t = (*uri)
            .query
            .afterLast
            .offset_from((*uri).query.first) as ::core::ffi::c_long as size_t;
        if php_zend_type_core::ptr_is_present(dest.is_null()) {
            if charsToWrite_6 > (INT_MAX as size_t).wrapping_sub(written as size_t) {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            if (written as size_t).wrapping_add(charsToWrite_6) <= maxChars as size_t {
                if charsToWrite_6
                    > (SIZE_MAX as usize)
                        .wrapping_div(
                            ::core::mem::size_of::<::core::ffi::c_char>() as usize,
                        )
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                memcpy(
                    dest.offset(written as isize) as *mut ::core::ffi::c_void,
                    (*uri).query.first as *const ::core::ffi::c_void,
                    charsToWrite_6
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                        ),
                );
                written = (written as size_t).wrapping_add(charsToWrite_6)
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            } else {
                *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                    as ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                    *charsWritten = 0 as ::core::ffi::c_int;
                }
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
        } else {
            if charsToWrite_6
                > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
            {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            *charsRequired = (*charsRequired as size_t).wrapping_add(charsToWrite_6)
                as ::core::ffi::c_int as ::core::ffi::c_int;
        }
    }
    if php_zend_type_core::ptr_is_present((*uri).fragment.first.is_null()) {
        if php_zend_type_core::ptr_is_present(dest.is_null()) {
            if written + 1 as ::core::ffi::c_int <= maxChars {
                memcpy(
                    dest.offset(written as isize) as *mut ::core::ffi::c_void,
                    b"#\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    (1 as size_t)
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                        ),
                );
                written += 1 as ::core::ffi::c_int;
            } else {
                *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                    as ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                    *charsWritten = 0 as ::core::ffi::c_int;
                }
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
        } else {
            if 1 as size_t > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t) {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            *charsRequired += 1 as ::core::ffi::c_int;
        }
        let charsToWrite_7: size_t = (*uri)
            .fragment
            .afterLast
            .offset_from((*uri).fragment.first) as ::core::ffi::c_long as size_t;
        if php_zend_type_core::ptr_is_present(dest.is_null()) {
            if charsToWrite_7 > (INT_MAX as size_t).wrapping_sub(written as size_t) {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            if (written as size_t).wrapping_add(charsToWrite_7) <= maxChars as size_t {
                if charsToWrite_7
                    > (SIZE_MAX as usize)
                        .wrapping_div(
                            ::core::mem::size_of::<::core::ffi::c_char>() as usize,
                        )
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                memcpy(
                    dest.offset(written as isize) as *mut ::core::ffi::c_void,
                    (*uri).fragment.first as *const ::core::ffi::c_void,
                    charsToWrite_7
                        .wrapping_mul(
                            ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                        ),
                );
                written = (written as size_t).wrapping_add(charsToWrite_7)
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            } else {
                *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                    as ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                    *charsWritten = 0 as ::core::ffi::c_int;
                }
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
        } else {
            if charsToWrite_7
                > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
            {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            *charsRequired = (*charsRequired as size_t).wrapping_add(charsToWrite_7)
                as ::core::ffi::c_int as ::core::ffi::c_int;
        }
    }
    if php_zend_type_core::ptr_is_present(dest.is_null()) {
        let fresh0 = written;
        written = written + 1;
        *dest.offset(fresh0 as isize) = '\0' as i32 as ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
            *charsWritten = written;
        }
    }
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriToStringCharsRequiredW(
    mut uri: *const UriUriW,
    mut charsRequired: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let MAX_CHARS: ::core::ffi::c_int = (-(1 as ::core::ffi::c_int)
        as ::core::ffi::c_uint >> 1 as ::core::ffi::c_int) as ::core::ffi::c_int;
    return uriToStringEngineW(
        ::core::ptr::null_mut::<wchar_t>(),
        uri,
        MAX_CHARS,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        charsRequired,
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriToStringW(
    mut dest: *mut wchar_t,
    mut uri: *const UriUriW,
    mut maxChars: ::core::ffi::c_int,
    mut charsWritten: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return uriToStringEngineW(
        dest,
        uri,
        maxChars,
        charsWritten,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
}
#[inline]
unsafe extern "C" fn uriToStringEngineW(
    mut dest: *mut wchar_t,
    mut uri: *const UriUriW,
    mut maxChars: ::core::ffi::c_int,
    mut charsWritten: *mut ::core::ffi::c_int,
    mut charsRequired: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut written: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if php_zend_type_core::ptr_is_absent(uri.is_null()) || php_zend_type_core::ptr_is_absent(dest.is_null()) && php_zend_type_core::ptr_is_absent(charsRequired.is_null()) {
        if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
            *charsWritten = 0 as ::core::ffi::c_int;
        }
        return URI_ERROR_NULL;
    }
    if maxChars < 1 as ::core::ffi::c_int {
        if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
            *charsWritten = 0 as ::core::ffi::c_int;
        }
        return URI_ERROR_TOSTRING_TOO_LONG;
    }
    maxChars -= 1;
    if php_zend_type_core::ptr_is_present(dest.is_null()) {
        *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as wchar_t;
    } else {
        *charsRequired = 0 as ::core::ffi::c_int;
    }
    if php_zend_type_core::ptr_is_present((*uri).scheme.first.is_null()) {
        let charsToWrite: size_t = (*uri)
            .scheme
            .afterLast
            .offset_from((*uri).scheme.first) as ::core::ffi::c_long as size_t;
        if php_zend_type_core::ptr_is_present(dest.is_null()) {
            if charsToWrite > (INT_MAX as size_t).wrapping_sub(written as size_t) {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            if (written as size_t).wrapping_add(charsToWrite) <= maxChars as size_t {
                if charsToWrite
                    > (SIZE_MAX as usize)
                        .wrapping_div(::core::mem::size_of::<wchar_t>() as usize)
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                memcpy(
                    dest.offset(written as isize) as *mut ::core::ffi::c_void,
                    (*uri).scheme.first as *const ::core::ffi::c_void,
                    charsToWrite
                        .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                );
                written = (written as size_t).wrapping_add(charsToWrite)
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            } else {
                *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as wchar_t;
                if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                    *charsWritten = 0 as ::core::ffi::c_int;
                }
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
        } else {
            if charsToWrite > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
            {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            *charsRequired = (*charsRequired as size_t).wrapping_add(charsToWrite)
                as ::core::ffi::c_int as ::core::ffi::c_int;
        }
        if php_zend_type_core::ptr_is_present(dest.is_null()) {
            if written + 1 as ::core::ffi::c_int <= maxChars {
                memcpy(
                    dest.offset(written as isize) as *mut ::core::ffi::c_void,
                    (b":\0\0\0\0\0\0\0" as *const u8 as *const [u8; 8]) as *const ::core::ffi::c_int
                        as *const ::core::ffi::c_void,
                    (1 as size_t)
                        .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                );
                written += 1 as ::core::ffi::c_int;
            } else {
                *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as wchar_t;
                if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                    *charsWritten = 0 as ::core::ffi::c_int;
                }
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
        } else {
            if 1 as size_t > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t) {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            *charsRequired += 1 as ::core::ffi::c_int;
        }
    }
    if uriHasHostW(uri) != 0 {
        if php_zend_type_core::ptr_is_present(dest.is_null()) {
            if written + 2 as ::core::ffi::c_int <= maxChars {
                memcpy(
                    dest.offset(written as isize) as *mut ::core::ffi::c_void,
                    (b"/\0\0\0/\0\0\0\0\0\0\0" as *const u8 as *const [u8; 12]) as *const ::core::ffi::c_int
                        as *const ::core::ffi::c_void,
                    (2 as size_t)
                        .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                );
                written += 2 as ::core::ffi::c_int;
            } else {
                *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as wchar_t;
                if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                    *charsWritten = 0 as ::core::ffi::c_int;
                }
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
        } else {
            if 2 as size_t > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t) {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            *charsRequired += 2 as ::core::ffi::c_int;
        }
        if php_zend_type_core::ptr_is_present((*uri).userInfo.first.is_null()) {
            let charsToWrite_0: size_t = (*uri)
                .userInfo
                .afterLast
                .offset_from((*uri).userInfo.first) as ::core::ffi::c_long as size_t;
            if php_zend_type_core::ptr_is_present(dest.is_null()) {
                if charsToWrite_0 > (INT_MAX as size_t).wrapping_sub(written as size_t) {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                if (written as size_t).wrapping_add(charsToWrite_0) <= maxChars as size_t
                {
                    if charsToWrite_0
                        > (SIZE_MAX as usize)
                            .wrapping_div(::core::mem::size_of::<wchar_t>() as usize)
                    {
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        (*uri).userInfo.first as *const ::core::ffi::c_void,
                        charsToWrite_0
                            .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                    );
                    written = (written as size_t).wrapping_add(charsToWrite_0)
                        as ::core::ffi::c_int as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as wchar_t;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                if written + 1 as ::core::ffi::c_int <= maxChars {
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        (b"@\0\0\0\0\0\0\0" as *const u8 as *const [u8; 8]) as *const ::core::ffi::c_int
                            as *const ::core::ffi::c_void,
                        (1 as size_t)
                            .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                    );
                    written += 1 as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as wchar_t;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
            } else {
                if charsToWrite_0 > (INT_MAX as size_t).wrapping_sub(1 as size_t)
                    || charsToWrite_0.wrapping_add(1 as size_t)
                        > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                *charsRequired = (*charsRequired as size_t)
                    .wrapping_add(charsToWrite_0.wrapping_add(1 as size_t))
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            }
        }
        if php_zend_type_core::ptr_is_present((*uri).hostData.ip4.is_null()) {
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while i < 4 as ::core::ffi::c_int {
                let value: ::core::ffi::c_uchar = (*(*uri).hostData.ip4)
                    .data[i as usize];
                let charsToWrite_1: ::core::ffi::c_int = if value as ::core::ffi::c_int
                    > 99 as ::core::ffi::c_int
                {
                    3 as ::core::ffi::c_int
                } else if value as ::core::ffi::c_int > 9 as ::core::ffi::c_int {
                    2 as ::core::ffi::c_int
                } else {
                    1 as ::core::ffi::c_int
                };
                if php_zend_type_core::ptr_is_present(dest.is_null()) {
                    if written + charsToWrite_1 <= maxChars {
                        let mut text: [wchar_t; 4] = [0; 4];
                        if value as ::core::ffi::c_int > 99 as ::core::ffi::c_int {
                            text[0 as ::core::ffi::c_int as usize] = ('0' as i32
                                + value as ::core::ffi::c_int / 100 as ::core::ffi::c_int)
                                as wchar_t;
                            text[1 as ::core::ffi::c_int as usize] = ('0' as i32
                                + value as ::core::ffi::c_int % 100 as ::core::ffi::c_int
                                    / 10 as ::core::ffi::c_int) as wchar_t;
                            text[2 as ::core::ffi::c_int as usize] = ('0' as i32
                                + value as ::core::ffi::c_int % 10 as ::core::ffi::c_int)
                                as wchar_t;
                        } else if value as ::core::ffi::c_int > 9 as ::core::ffi::c_int {
                            text[0 as ::core::ffi::c_int as usize] = ('0' as i32
                                + value as ::core::ffi::c_int / 10 as ::core::ffi::c_int)
                                as wchar_t;
                            text[1 as ::core::ffi::c_int as usize] = ('0' as i32
                                + value as ::core::ffi::c_int % 10 as ::core::ffi::c_int)
                                as wchar_t;
                        } else {
                            text[0 as ::core::ffi::c_int as usize] = ('0' as i32
                                + value as ::core::ffi::c_int) as wchar_t;
                        }
                        text[charsToWrite_1 as usize] = '\0' as i32 as wchar_t;
                        memcpy(
                            dest.offset(written as isize) as *mut ::core::ffi::c_void,
                            &raw mut text as *mut wchar_t as *const ::core::ffi::c_void,
                            (charsToWrite_1 as size_t)
                                .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                        );
                        written += charsToWrite_1;
                    } else {
                        *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                            as wchar_t;
                        if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                            *charsWritten = 0 as ::core::ffi::c_int;
                        }
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                    if i < 3 as ::core::ffi::c_int {
                        if written + 1 as ::core::ffi::c_int <= maxChars {
                            memcpy(
                                dest.offset(written as isize) as *mut ::core::ffi::c_void,
                                (b".\0\0\0\0\0\0\0" as *const u8 as *const [u8; 8]) as *const ::core::ffi::c_int
                                    as *const ::core::ffi::c_void,
                                (1 as size_t)
                                    .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                            );
                            written += 1 as ::core::ffi::c_int;
                        } else {
                            *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                                as wchar_t;
                            if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                                *charsWritten = 0 as ::core::ffi::c_int;
                            }
                            return URI_ERROR_TOSTRING_TOO_LONG;
                        }
                    }
                } else {
                    let extra: ::core::ffi::c_int = if i == 3 as ::core::ffi::c_int {
                        0 as ::core::ffi::c_int
                    } else {
                        1 as ::core::ffi::c_int
                    };
                    if charsToWrite_1 > INT_MAX - extra
                        || charsToWrite_1 + extra > INT_MAX - *charsRequired
                    {
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                    *charsRequired += charsToWrite_1 + extra;
                }
                i += 1;
            }
        } else if php_zend_type_core::ptr_is_present((*uri).hostData.ip6.is_null()) {
            let mut i_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            if php_zend_type_core::ptr_is_present(dest.is_null()) {
                if written + 1 as ::core::ffi::c_int <= maxChars {
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        (b"[\0\0\0\0\0\0\0" as *const u8 as *const [u8; 8]) as *const ::core::ffi::c_int
                            as *const ::core::ffi::c_void,
                        (1 as size_t)
                            .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                    );
                    written += 1 as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as wchar_t;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
            } else {
                if 1 as size_t
                    > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                *charsRequired += 1 as ::core::ffi::c_int;
            }
            while i_0 < 16 as ::core::ffi::c_int {
                let value_0: ::core::ffi::c_uchar = (*(*uri).hostData.ip6)
                    .data[i_0 as usize];
                if php_zend_type_core::ptr_is_present(dest.is_null()) {
                    if written + 2 as ::core::ffi::c_int <= maxChars {
                        let mut text_0: [wchar_t; 3] = [0; 3];
                        text_0[0 as ::core::ffi::c_int as usize] = uriHexToLetterExW(
                            (value_0 as ::core::ffi::c_int / 16 as ::core::ffi::c_int)
                                as ::core::ffi::c_uint,
                            URI_FALSE,
                        );
                        text_0[1 as ::core::ffi::c_int as usize] = uriHexToLetterExW(
                            (value_0 as ::core::ffi::c_int % 16 as ::core::ffi::c_int)
                                as ::core::ffi::c_uint,
                            URI_FALSE,
                        );
                        text_0[2 as ::core::ffi::c_int as usize] = '\0' as i32
                            as wchar_t;
                        memcpy(
                            dest.offset(written as isize) as *mut ::core::ffi::c_void,
                            &raw mut text_0 as *mut wchar_t
                                as *const ::core::ffi::c_void,
                            (2 as size_t)
                                .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                        );
                        written += 2 as ::core::ffi::c_int;
                    } else {
                        *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                            as wchar_t;
                        if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                            *charsWritten = 0 as ::core::ffi::c_int;
                        }
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                } else {
                    if 2 as size_t
                        > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                    {
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                    *charsRequired += 2 as ::core::ffi::c_int;
                }
                if i_0 & 1 as ::core::ffi::c_int == 1 as ::core::ffi::c_int
                    && i_0 < 15 as ::core::ffi::c_int
                {
                    if php_zend_type_core::ptr_is_present(dest.is_null()) {
                        if written + 1 as ::core::ffi::c_int <= maxChars {
                            memcpy(
                                dest.offset(written as isize) as *mut ::core::ffi::c_void,
                                (b":\0\0\0\0\0\0\0" as *const u8 as *const [u8; 8]) as *const ::core::ffi::c_int
                                    as *const ::core::ffi::c_void,
                                (1 as size_t)
                                    .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                            );
                            written += 1 as ::core::ffi::c_int;
                        } else {
                            *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                                as wchar_t;
                            if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                                *charsWritten = 0 as ::core::ffi::c_int;
                            }
                            return URI_ERROR_TOSTRING_TOO_LONG;
                        }
                    } else {
                        if 1 as size_t
                            > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                        {
                            return URI_ERROR_TOSTRING_TOO_LONG;
                        }
                        *charsRequired += 1 as ::core::ffi::c_int;
                    }
                }
                i_0 += 1;
            }
            if php_zend_type_core::ptr_is_present(dest.is_null()) {
                if written + 1 as ::core::ffi::c_int <= maxChars {
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        (b"]\0\0\0\0\0\0\0" as *const u8 as *const [u8; 8]) as *const ::core::ffi::c_int
                            as *const ::core::ffi::c_void,
                        (1 as size_t)
                            .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                    );
                    written += 1 as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as wchar_t;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
            } else {
                if 1 as size_t
                    > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                *charsRequired += 1 as ::core::ffi::c_int;
            }
        } else if php_zend_type_core::ptr_is_present((*uri).hostData.ipFuture.first.is_null()) {
            let charsToWrite_2: size_t = (*uri)
                .hostData
                .ipFuture
                .afterLast
                .offset_from((*uri).hostData.ipFuture.first) as ::core::ffi::c_long
                as size_t;
            if php_zend_type_core::ptr_is_present(dest.is_null()) {
                if written + 1 as ::core::ffi::c_int <= maxChars {
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        (b"[\0\0\0\0\0\0\0" as *const u8 as *const [u8; 8]) as *const ::core::ffi::c_int
                            as *const ::core::ffi::c_void,
                        (1 as size_t)
                            .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                    );
                    written += 1 as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as wchar_t;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                if charsToWrite_2 > (INT_MAX as size_t).wrapping_sub(written as size_t) {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                if (written as size_t).wrapping_add(charsToWrite_2) <= maxChars as size_t
                {
                    if charsToWrite_2
                        > (SIZE_MAX as usize)
                            .wrapping_div(::core::mem::size_of::<wchar_t>() as usize)
                    {
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        (*uri).hostData.ipFuture.first as *const ::core::ffi::c_void,
                        charsToWrite_2
                            .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                    );
                    written = (written as size_t).wrapping_add(charsToWrite_2)
                        as ::core::ffi::c_int as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as wchar_t;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                if written + 1 as ::core::ffi::c_int <= maxChars {
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        (b"]\0\0\0\0\0\0\0" as *const u8 as *const [u8; 8]) as *const ::core::ffi::c_int
                            as *const ::core::ffi::c_void,
                        (1 as size_t)
                            .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                    );
                    written += 1 as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as wchar_t;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
            } else {
                if charsToWrite_2
                    > (INT_MAX as size_t)
                        .wrapping_sub(1 as size_t)
                        .wrapping_sub(1 as size_t)
                    || (1 as size_t)
                        .wrapping_add(charsToWrite_2)
                        .wrapping_add(1 as size_t)
                        > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                *charsRequired = (*charsRequired as size_t)
                    .wrapping_add(
                        (1 as size_t)
                            .wrapping_add(charsToWrite_2)
                            .wrapping_add(1 as size_t),
                    ) as ::core::ffi::c_int as ::core::ffi::c_int;
            }
        } else if php_zend_type_core::ptr_is_present((*uri).hostText.first.is_null()) {
            let charsToWrite_3: size_t = (*uri)
                .hostText
                .afterLast
                .offset_from((*uri).hostText.first) as ::core::ffi::c_long as size_t;
            if php_zend_type_core::ptr_is_present(dest.is_null()) {
                if charsToWrite_3 > (INT_MAX as size_t).wrapping_sub(written as size_t) {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                if (written as size_t).wrapping_add(charsToWrite_3) <= maxChars as size_t
                {
                    if charsToWrite_3
                        > (SIZE_MAX as usize)
                            .wrapping_div(::core::mem::size_of::<wchar_t>() as usize)
                    {
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        (*uri).hostText.first as *const ::core::ffi::c_void,
                        charsToWrite_3
                            .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                    );
                    written = (written as size_t).wrapping_add(charsToWrite_3)
                        as ::core::ffi::c_int as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as wchar_t;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
            } else {
                if charsToWrite_3
                    > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                *charsRequired = (*charsRequired as size_t).wrapping_add(charsToWrite_3)
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            }
        }
        if php_zend_type_core::ptr_is_present((*uri).portText.first.is_null()) {
            let charsToWrite_4: size_t = (*uri)
                .portText
                .afterLast
                .offset_from((*uri).portText.first) as ::core::ffi::c_long as size_t;
            if php_zend_type_core::ptr_is_present(dest.is_null()) {
                if written + 1 as ::core::ffi::c_int <= maxChars {
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        (b":\0\0\0\0\0\0\0" as *const u8 as *const [u8; 8]) as *const ::core::ffi::c_int
                            as *const ::core::ffi::c_void,
                        (1 as size_t)
                            .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                    );
                    written += 1 as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as wchar_t;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                if charsToWrite_4 > (INT_MAX as size_t).wrapping_sub(written as size_t) {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                if (written as size_t).wrapping_add(charsToWrite_4) <= maxChars as size_t
                {
                    if charsToWrite_4
                        > (SIZE_MAX as usize)
                            .wrapping_div(::core::mem::size_of::<wchar_t>() as usize)
                    {
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        (*uri).portText.first as *const ::core::ffi::c_void,
                        charsToWrite_4
                            .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                    );
                    written = (written as size_t).wrapping_add(charsToWrite_4)
                        as ::core::ffi::c_int as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as wchar_t;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
            } else {
                if charsToWrite_4 > (INT_MAX as size_t).wrapping_sub(1 as size_t)
                    || (1 as size_t).wrapping_add(charsToWrite_4)
                        > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                *charsRequired = (*charsRequired as size_t)
                    .wrapping_add((1 as size_t).wrapping_add(charsToWrite_4))
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            }
        }
    }
    if php_zend_type_core::value_is_nonzero((*uri).absolutePath) || php_zend_type_core::ptr_is_present((*uri).pathHead.is_null()) && uriHasHostW(uri) != 0 {
        if php_zend_type_core::ptr_is_present(dest.is_null()) {
            if written + 1 as ::core::ffi::c_int <= maxChars {
                memcpy(
                    dest.offset(written as isize) as *mut ::core::ffi::c_void,
                    (b"/\0\0\0\0\0\0\0" as *const u8 as *const [u8; 8]) as *const ::core::ffi::c_int
                        as *const ::core::ffi::c_void,
                    (1 as size_t)
                        .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                );
                written += 1 as ::core::ffi::c_int;
            } else {
                *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as wchar_t;
                if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                    *charsWritten = 0 as ::core::ffi::c_int;
                }
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
        } else {
            if 1 as size_t > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t) {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            *charsRequired += 1 as ::core::ffi::c_int;
        }
    }
    if php_zend_type_core::ptr_is_present((*uri).pathHead.is_null()) {
        let mut walker: *mut UriPathSegmentW = (*uri).pathHead;
        loop {
            let charsToWrite_5: size_t = (*walker)
                .text
                .afterLast
                .offset_from((*walker).text.first) as ::core::ffi::c_long as size_t;
            if php_zend_type_core::ptr_is_present(dest.is_null()) {
                if charsToWrite_5 > (INT_MAX as size_t).wrapping_sub(written as size_t) {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                if (written as size_t).wrapping_add(charsToWrite_5) <= maxChars as size_t
                {
                    if charsToWrite_5
                        > (SIZE_MAX as usize)
                            .wrapping_div(::core::mem::size_of::<wchar_t>() as usize)
                    {
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                    memcpy(
                        dest.offset(written as isize) as *mut ::core::ffi::c_void,
                        (*walker).text.first as *const ::core::ffi::c_void,
                        charsToWrite_5
                            .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                    );
                    written = (written as size_t).wrapping_add(charsToWrite_5)
                        as ::core::ffi::c_int as ::core::ffi::c_int;
                } else {
                    *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                        as wchar_t;
                    if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                        *charsWritten = 0 as ::core::ffi::c_int;
                    }
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
            } else {
                if charsToWrite_5
                    > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                *charsRequired = (*charsRequired as size_t).wrapping_add(charsToWrite_5)
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            }
            if php_zend_type_core::ptr_is_present((*walker).next.is_null()) {
                if php_zend_type_core::ptr_is_present(dest.is_null()) {
                    if written + 1 as ::core::ffi::c_int <= maxChars {
                        memcpy(
                            dest.offset(written as isize) as *mut ::core::ffi::c_void,
                            (b"/\0\0\0\0\0\0\0" as *const u8 as *const [u8; 8]) as *const ::core::ffi::c_int
                                as *const ::core::ffi::c_void,
                            (1 as size_t)
                                .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                        );
                        written += 1 as ::core::ffi::c_int;
                    } else {
                        *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                            as wchar_t;
                        if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                            *charsWritten = 0 as ::core::ffi::c_int;
                        }
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                } else {
                    if 1 as size_t
                        > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
                    {
                        return URI_ERROR_TOSTRING_TOO_LONG;
                    }
                    *charsRequired += 1 as ::core::ffi::c_int;
                }
            }
            walker = (*walker).next as *mut UriPathSegmentW;
            if php_zend_type_core::ptr_is_absent(walker.is_null()) {
                break;
            }
        }
    }
    if php_zend_type_core::ptr_is_present((*uri).query.first.is_null()) {
        if php_zend_type_core::ptr_is_present(dest.is_null()) {
            if written + 1 as ::core::ffi::c_int <= maxChars {
                memcpy(
                    dest.offset(written as isize) as *mut ::core::ffi::c_void,
                    (b"?\0\0\0\0\0\0\0" as *const u8 as *const [u8; 8]) as *const ::core::ffi::c_int
                        as *const ::core::ffi::c_void,
                    (1 as size_t)
                        .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                );
                written += 1 as ::core::ffi::c_int;
            } else {
                *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as wchar_t;
                if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                    *charsWritten = 0 as ::core::ffi::c_int;
                }
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
        } else {
            if 1 as size_t > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t) {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            *charsRequired += 1 as ::core::ffi::c_int;
        }
        let charsToWrite_6: size_t = (*uri)
            .query
            .afterLast
            .offset_from((*uri).query.first) as ::core::ffi::c_long as size_t;
        if php_zend_type_core::ptr_is_present(dest.is_null()) {
            if charsToWrite_6 > (INT_MAX as size_t).wrapping_sub(written as size_t) {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            if (written as size_t).wrapping_add(charsToWrite_6) <= maxChars as size_t {
                if charsToWrite_6
                    > (SIZE_MAX as usize)
                        .wrapping_div(::core::mem::size_of::<wchar_t>() as usize)
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                memcpy(
                    dest.offset(written as isize) as *mut ::core::ffi::c_void,
                    (*uri).query.first as *const ::core::ffi::c_void,
                    charsToWrite_6
                        .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                );
                written = (written as size_t).wrapping_add(charsToWrite_6)
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            } else {
                *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as wchar_t;
                if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                    *charsWritten = 0 as ::core::ffi::c_int;
                }
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
        } else {
            if charsToWrite_6
                > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
            {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            *charsRequired = (*charsRequired as size_t).wrapping_add(charsToWrite_6)
                as ::core::ffi::c_int as ::core::ffi::c_int;
        }
    }
    if php_zend_type_core::ptr_is_present((*uri).fragment.first.is_null()) {
        if php_zend_type_core::ptr_is_present(dest.is_null()) {
            if written + 1 as ::core::ffi::c_int <= maxChars {
                memcpy(
                    dest.offset(written as isize) as *mut ::core::ffi::c_void,
                    (b"#\0\0\0\0\0\0\0" as *const u8 as *const [u8; 8]) as *const ::core::ffi::c_int
                        as *const ::core::ffi::c_void,
                    (1 as size_t)
                        .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                );
                written += 1 as ::core::ffi::c_int;
            } else {
                *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as wchar_t;
                if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                    *charsWritten = 0 as ::core::ffi::c_int;
                }
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
        } else {
            if 1 as size_t > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t) {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            *charsRequired += 1 as ::core::ffi::c_int;
        }
        let charsToWrite_7: size_t = (*uri)
            .fragment
            .afterLast
            .offset_from((*uri).fragment.first) as ::core::ffi::c_long as size_t;
        if php_zend_type_core::ptr_is_present(dest.is_null()) {
            if charsToWrite_7 > (INT_MAX as size_t).wrapping_sub(written as size_t) {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            if (written as size_t).wrapping_add(charsToWrite_7) <= maxChars as size_t {
                if charsToWrite_7
                    > (SIZE_MAX as usize)
                        .wrapping_div(::core::mem::size_of::<wchar_t>() as usize)
                {
                    return URI_ERROR_TOSTRING_TOO_LONG;
                }
                memcpy(
                    dest.offset(written as isize) as *mut ::core::ffi::c_void,
                    (*uri).fragment.first as *const ::core::ffi::c_void,
                    charsToWrite_7
                        .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                );
                written = (written as size_t).wrapping_add(charsToWrite_7)
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            } else {
                *dest.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as wchar_t;
                if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
                    *charsWritten = 0 as ::core::ffi::c_int;
                }
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
        } else {
            if charsToWrite_7
                > (INT_MAX as size_t).wrapping_sub(*charsRequired as size_t)
            {
                return URI_ERROR_TOSTRING_TOO_LONG;
            }
            *charsRequired = (*charsRequired as size_t).wrapping_add(charsToWrite_7)
                as ::core::ffi::c_int as ::core::ffi::c_int;
        }
    }
    if php_zend_type_core::ptr_is_present(dest.is_null()) {
        let fresh1 = written;
        written = written + 1;
        *dest.offset(fresh1 as isize) = '\0' as i32 as wchar_t;
        if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
            *charsWritten = written;
        }
    }
    return URI_SUCCESS;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
