extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn uriEscapeExA(
        inFirst: *const ::core::ffi::c_char,
        inAfterLast: *const ::core::ffi::c_char,
        out: *mut ::core::ffi::c_char,
        spaceToPlus: UriBool,
        normalizeBreaks: UriBool,
    ) -> *mut ::core::ffi::c_char;
    fn uriUnescapeInPlaceExA(
        inout: *mut ::core::ffi::c_char,
        plusToSpace: UriBool,
        breakConversion: UriBreakConversion,
    ) -> *const ::core::ffi::c_char;
    fn uriEscapeExW(
        inFirst: *const wchar_t,
        inAfterLast: *const wchar_t,
        out: *mut wchar_t,
        spaceToPlus: UriBool,
        normalizeBreaks: UriBool,
    ) -> *mut wchar_t;
    fn uriUnescapeInPlaceExW(
        inout: *mut wchar_t,
        plusToSpace: UriBool,
        breakConversion: UriBreakConversion,
    ) -> *const wchar_t;
    fn wcsncmp(
        __s1: *const wchar_t,
        __s2: *const wchar_t,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn wcslen(__s: *const wchar_t) -> ::core::ffi::c_ulong;
}
pub type UriBool = ::core::ffi::c_int;
pub type size_t = usize;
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
pub const URI_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URI_ERROR_NULL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const URI_ERROR_OUTPUT_TOO_LARGE: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const SIZE_MAX: usize = usize::MAX;
#[inline]
unsafe extern "C" fn uriFilenameToUriStringA(
    mut filename: *const ::core::ffi::c_char,
    mut uriString: *mut ::core::ffi::c_char,
    mut fromUnix: UriBool,
) -> ::core::ffi::c_int {
    let mut input: *const ::core::ffi::c_char = filename;
    let mut afterLastSep: *const ::core::ffi::c_char = input;
    let mut firstSegment: UriBool = URI_TRUE;
    let mut output: *mut ::core::ffi::c_char = uriString;
    let mut absolute: UriBool = 0;
    let mut is_windows_network: UriBool = 0;
    if php_zend_type_core::ptr_is_absent(filename.is_null()) || php_zend_type_core::ptr_is_absent(uriString.is_null()) {
        return URI_ERROR_NULL;
    }
    is_windows_network = (*filename.offset(0 as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int == '\\' as i32
        && *filename.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\\' as i32) as ::core::ffi::c_int as UriBool;
    absolute = (if php_zend_type_core::value_is_nonzero(fromUnix) {
        (*filename.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '/' as i32) as ::core::ffi::c_int
    } else {
        (*filename.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '\0' as i32
            && *filename.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == ':' as i32 || php_zend_type_core::value_is_nonzero(is_windows_network)) as ::core::ffi::c_int
    }) as UriBool;
    if php_zend_type_core::value_is_nonzero(absolute) {
        let prefix: *const ::core::ffi::c_char = if php_zend_type_core::value_is_nonzero(fromUnix) {
            b"file://\0" as *const u8 as *const ::core::ffi::c_char
        } else if php_zend_type_core::value_is_nonzero(is_windows_network) {
            b"file:\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"file:///\0" as *const u8 as *const ::core::ffi::c_char
        };
        let prefixLen: size_t = strlen(prefix) as size_t;
        if prefixLen
            > (SIZE_MAX as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
        {
            return URI_ERROR_OUTPUT_TOO_LARGE;
        }
        memcpy(
            uriString as *mut ::core::ffi::c_void,
            prefix as *const ::core::ffi::c_void,
            prefixLen
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
        );
        output = output.offset(prefixLen as isize);
    }
    loop {
        if *input.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\0' as i32
            || php_zend_type_core::value_is_nonzero(fromUnix)
                && *input.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '/' as i32
            || php_zend_type_core::value_is_zero(fromUnix)
                && *input.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '\\' as i32
        {
            if afterLastSep < input {
                if php_zend_type_core::value_is_zero(fromUnix) && php_zend_type_core::value_is_nonzero(absolute) && firstSegment == URI_TRUE {
                    let charsToCopy: size_t = input.offset_from(afterLastSep)
                        as ::core::ffi::c_long as size_t;
                    if charsToCopy
                        > (SIZE_MAX as usize)
                            .wrapping_div(
                                ::core::mem::size_of::<::core::ffi::c_char>() as usize,
                            )
                    {
                        return URI_ERROR_OUTPUT_TOO_LARGE;
                    }
                    memcpy(
                        output as *mut ::core::ffi::c_void,
                        afterLastSep as *const ::core::ffi::c_void,
                        charsToCopy
                            .wrapping_mul(
                                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                            ),
                    );
                    output = output.offset(charsToCopy as isize);
                } else {
                    output = uriEscapeExA(
                        afterLastSep,
                        input,
                        output,
                        URI_FALSE,
                        URI_FALSE,
                    );
                }
            }
            firstSegment = URI_FALSE as UriBool;
        }
        if *input.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '\0' as i32
        {
            *output.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
                as ::core::ffi::c_char;
            break;
        } else {
            if php_zend_type_core::value_is_nonzero(fromUnix)
                && *input.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '/' as i32
            {
                *output.offset(0 as ::core::ffi::c_int as isize) = '/' as i32
                    as ::core::ffi::c_char;
                output = output.offset(1);
                afterLastSep = input.offset(1 as ::core::ffi::c_int as isize);
            } else if php_zend_type_core::value_is_zero(fromUnix)
                && *input.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '\\' as i32
            {
                *output.offset(0 as ::core::ffi::c_int as isize) = '/' as i32
                    as ::core::ffi::c_char;
                output = output.offset(1);
                afterLastSep = input.offset(1 as ::core::ffi::c_int as isize);
            }
            input = input.offset(1);
        }
    }
    return URI_SUCCESS;
}
#[inline]
unsafe extern "C" fn uriUriStringToFilenameA(
    mut uriString: *const ::core::ffi::c_char,
    mut filename: *mut ::core::ffi::c_char,
    mut toUnix: UriBool,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(uriString.is_null()) || php_zend_type_core::ptr_is_absent(filename.is_null()) {
        return URI_ERROR_NULL;
    }
    let file_unknown_slashes: UriBool = (strncmp(
        uriString,
        b"file:\0" as *const u8 as *const ::core::ffi::c_char,
        strlen(b"file:\0" as *const u8 as *const ::core::ffi::c_char),
    ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    let file_one_or_more_slashes: UriBool = (php_zend_type_core::value_is_nonzero(file_unknown_slashes)
        && strncmp(
            uriString,
            b"file:/\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"file:/\0" as *const u8 as *const ::core::ffi::c_char),
        ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    let file_two_or_more_slashes: UriBool = (php_zend_type_core::value_is_nonzero(file_one_or_more_slashes)
        && strncmp(
            uriString,
            b"file://\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"file://\0" as *const u8 as *const ::core::ffi::c_char),
        ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    let file_three_or_more_slashes: UriBool = (php_zend_type_core::value_is_nonzero(file_two_or_more_slashes)
        && strncmp(
            uriString,
            b"file:///\0" as *const u8 as *const ::core::ffi::c_char,
            strlen(b"file:///\0" as *const u8 as *const ::core::ffi::c_char),
        ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    let charsToSkip: size_t = if php_zend_type_core::value_is_nonzero(file_two_or_more_slashes) {
        if php_zend_type_core::value_is_nonzero(file_three_or_more_slashes) {
            if php_zend_type_core::value_is_nonzero(toUnix) {
                strlen(b"file://\0" as *const u8 as *const ::core::ffi::c_char) as size_t
            } else {
                strlen(b"file:///\0" as *const u8 as *const ::core::ffi::c_char)
                    as size_t
            }
        } else {
            strlen(b"file://\0" as *const u8 as *const ::core::ffi::c_char) as size_t
        }
    } else if php_zend_type_core::value_is_nonzero(file_one_or_more_slashes) && php_zend_type_core::value_is_nonzero(toUnix) {
        strlen(b"file:\0" as *const u8 as *const ::core::ffi::c_char) as size_t
    } else if php_zend_type_core::value_is_zero(toUnix) && php_zend_type_core::value_is_nonzero(file_unknown_slashes) && php_zend_type_core::value_is_zero(file_one_or_more_slashes) {
        strlen(b"file:\0" as *const u8 as *const ::core::ffi::c_char) as size_t
    } else {
        0 as size_t
    };
    let charsToCopy: size_t = (strlen(uriString.offset(charsToSkip as isize)) as size_t)
        .wrapping_add(1 as size_t);
    let is_windows_network_with_authority: UriBool = (toUnix == URI_FALSE
        && php_zend_type_core::value_is_nonzero(file_two_or_more_slashes) && php_zend_type_core::value_is_zero(file_three_or_more_slashes))
        as ::core::ffi::c_int;
    let unescape_target: *mut ::core::ffi::c_char = if is_windows_network_with_authority
        != 0
    {
        filename.offset(2 as ::core::ffi::c_int as isize)
    } else {
        filename
    };
    if php_zend_type_core::value_is_nonzero(is_windows_network_with_authority) {
        *filename.offset(0 as ::core::ffi::c_int as isize) = '\\' as i32
            as ::core::ffi::c_char;
        *filename.offset(1 as ::core::ffi::c_int as isize) = '\\' as i32
            as ::core::ffi::c_char;
    }
    memcpy(
        unescape_target as *mut ::core::ffi::c_void,
        uriString.offset(charsToSkip as isize) as *const ::core::ffi::c_void,
        charsToCopy.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
    );
    uriUnescapeInPlaceExA(filename, URI_FALSE, URI_BR_DONT_TOUCH);
    if php_zend_type_core::value_is_zero(toUnix) {
        let mut walker: *mut ::core::ffi::c_char = filename;
        while *walker.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            != '\0' as i32
        {
            if *walker.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '/' as i32
            {
                *walker.offset(0 as ::core::ffi::c_int as isize) = '\\' as i32
                    as ::core::ffi::c_char;
            }
            walker = walker.offset(1);
        }
    }
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriUnixFilenameToUriStringA(
    mut filename: *const ::core::ffi::c_char,
    mut uriString: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return uriFilenameToUriStringA(filename, uriString, URI_TRUE);
}
#[no_mangle]
pub unsafe extern "C" fn uriWindowsFilenameToUriStringA(
    mut filename: *const ::core::ffi::c_char,
    mut uriString: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return uriFilenameToUriStringA(filename, uriString, URI_FALSE);
}
#[no_mangle]
pub unsafe extern "C" fn uriUriStringToUnixFilenameA(
    mut uriString: *const ::core::ffi::c_char,
    mut filename: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return uriUriStringToFilenameA(uriString, filename, URI_TRUE);
}
#[no_mangle]
pub unsafe extern "C" fn uriUriStringToWindowsFilenameA(
    mut uriString: *const ::core::ffi::c_char,
    mut filename: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return uriUriStringToFilenameA(uriString, filename, URI_FALSE);
}
#[inline]
unsafe extern "C" fn uriFilenameToUriStringW(
    mut filename: *const wchar_t,
    mut uriString: *mut wchar_t,
    mut fromUnix: UriBool,
) -> ::core::ffi::c_int {
    let mut input: *const wchar_t = filename;
    let mut afterLastSep: *const wchar_t = input;
    let mut firstSegment: UriBool = URI_TRUE;
    let mut output: *mut wchar_t = uriString;
    let mut absolute: UriBool = 0;
    let mut is_windows_network: UriBool = 0;
    if php_zend_type_core::ptr_is_absent(filename.is_null()) || php_zend_type_core::ptr_is_absent(uriString.is_null()) {
        return URI_ERROR_NULL;
    }
    is_windows_network = (*filename.offset(0 as ::core::ffi::c_int as isize)
        == '\\' as i32
        && *filename.offset(1 as ::core::ffi::c_int as isize) == '\\' as i32)
        as ::core::ffi::c_int as UriBool;
    absolute = (if php_zend_type_core::value_is_nonzero(fromUnix) {
        (*filename.offset(0 as ::core::ffi::c_int as isize) == '/' as i32)
            as ::core::ffi::c_int
    } else {
        (*filename.offset(0 as ::core::ffi::c_int as isize) != '\0' as i32
            && *filename.offset(1 as ::core::ffi::c_int as isize) == ':' as i32
            || php_zend_type_core::value_is_nonzero(is_windows_network)) as ::core::ffi::c_int
    }) as UriBool;
    if php_zend_type_core::value_is_nonzero(absolute) {
        let prefix: *const wchar_t = if php_zend_type_core::value_is_nonzero(fromUnix) {
            (b"f\0\0\0i\0\0\0l\0\0\0e\0\0\0:\0\0\0/\0\0\0/\0\0\0\0\0\0\0" as *const u8 as *const [u8; 32])
                as *const wchar_t
        } else if php_zend_type_core::value_is_nonzero(is_windows_network) {
            (b"f\0\0\0i\0\0\0l\0\0\0e\0\0\0:\0\0\0\0\0\0\0" as *const u8 as *const [u8; 24]) as *const wchar_t
        } else {
            (b"f\0\0\0i\0\0\0l\0\0\0e\0\0\0:\0\0\0/\0\0\0/\0\0\0/\0\0\0\0\0\0\0" as *const u8 as *const [u8; 36])
                as *const wchar_t
        };
        let prefixLen: size_t = wcslen(prefix) as size_t;
        if prefixLen
            > (SIZE_MAX as usize)
                .wrapping_div(::core::mem::size_of::<wchar_t>() as usize)
        {
            return URI_ERROR_OUTPUT_TOO_LARGE;
        }
        memcpy(
            uriString as *mut ::core::ffi::c_void,
            prefix as *const ::core::ffi::c_void,
            prefixLen.wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
        );
        output = output.offset(prefixLen as isize);
    }
    loop {
        if *input.offset(0 as ::core::ffi::c_int as isize) == '\0' as i32
            || php_zend_type_core::value_is_nonzero(fromUnix)
                && *input.offset(0 as ::core::ffi::c_int as isize) == '/' as i32
            || php_zend_type_core::value_is_zero(fromUnix)
                && *input.offset(0 as ::core::ffi::c_int as isize) == '\\' as i32
        {
            if afterLastSep < input {
                if php_zend_type_core::value_is_zero(fromUnix) && php_zend_type_core::value_is_nonzero(absolute) && firstSegment == URI_TRUE {
                    let charsToCopy: size_t = input.offset_from(afterLastSep)
                        as ::core::ffi::c_long as size_t;
                    if charsToCopy
                        > (SIZE_MAX as usize)
                            .wrapping_div(::core::mem::size_of::<wchar_t>() as usize)
                    {
                        return URI_ERROR_OUTPUT_TOO_LARGE;
                    }
                    memcpy(
                        output as *mut ::core::ffi::c_void,
                        afterLastSep as *const ::core::ffi::c_void,
                        charsToCopy
                            .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
                    );
                    output = output.offset(charsToCopy as isize);
                } else {
                    output = uriEscapeExW(
                        afterLastSep,
                        input,
                        output,
                        URI_FALSE,
                        URI_FALSE,
                    );
                }
            }
            firstSegment = URI_FALSE as UriBool;
        }
        if *input.offset(0 as ::core::ffi::c_int as isize) == '\0' as i32 {
            *output.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as wchar_t;
            break;
        } else {
            if php_zend_type_core::value_is_nonzero(fromUnix)
                && *input.offset(0 as ::core::ffi::c_int as isize) == '/' as i32
            {
                *output.offset(0 as ::core::ffi::c_int as isize) = '/' as i32 as wchar_t;
                output = output.offset(1);
                afterLastSep = input.offset(1 as ::core::ffi::c_int as isize);
            } else if php_zend_type_core::value_is_zero(fromUnix)
                && *input.offset(0 as ::core::ffi::c_int as isize) == '\\' as i32
            {
                *output.offset(0 as ::core::ffi::c_int as isize) = '/' as i32 as wchar_t;
                output = output.offset(1);
                afterLastSep = input.offset(1 as ::core::ffi::c_int as isize);
            }
            input = input.offset(1);
        }
    }
    return URI_SUCCESS;
}
#[inline]
unsafe extern "C" fn uriUriStringToFilenameW(
    mut uriString: *const wchar_t,
    mut filename: *mut wchar_t,
    mut toUnix: UriBool,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(uriString.is_null()) || php_zend_type_core::ptr_is_absent(filename.is_null()) {
        return URI_ERROR_NULL;
    }
    let file_unknown_slashes: UriBool = (wcsncmp(
        uriString,
        (b"f\0\0\0i\0\0\0l\0\0\0e\0\0\0:\0\0\0\0\0\0\0" as *const u8 as *const [u8; 24]) as *const wchar_t,
        wcslen(
            (b"f\0\0\0i\0\0\0l\0\0\0e\0\0\0:\0\0\0\0\0\0\0" as *const u8 as *const [u8; 24]) as *const wchar_t,
        ) as size_t,
    ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    let file_one_or_more_slashes: UriBool = (php_zend_type_core::value_is_nonzero(file_unknown_slashes)
        && wcsncmp(
            uriString,
            (b"f\0\0\0i\0\0\0l\0\0\0e\0\0\0:\0\0\0/\0\0\0\0\0\0\0" as *const u8 as *const [u8; 28]) as *const wchar_t,
            wcslen(
                (b"f\0\0\0i\0\0\0l\0\0\0e\0\0\0:\0\0\0/\0\0\0\0\0\0\0" as *const u8 as *const [u8; 28])
                    as *const wchar_t,
            ) as size_t,
        ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    let file_two_or_more_slashes: UriBool = (php_zend_type_core::value_is_nonzero(file_one_or_more_slashes)
        && wcsncmp(
            uriString,
            (b"f\0\0\0i\0\0\0l\0\0\0e\0\0\0:\0\0\0/\0\0\0/\0\0\0\0\0\0\0" as *const u8 as *const [u8; 32])
                as *const wchar_t,
            wcslen(
                (b"f\0\0\0i\0\0\0l\0\0\0e\0\0\0:\0\0\0/\0\0\0/\0\0\0\0\0\0\0" as *const u8 as *const [u8; 32])
                    as *const wchar_t,
            ) as size_t,
        ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    let file_three_or_more_slashes: UriBool = (php_zend_type_core::value_is_nonzero(file_two_or_more_slashes)
        && wcsncmp(
            uriString,
            (b"f\0\0\0i\0\0\0l\0\0\0e\0\0\0:\0\0\0/\0\0\0/\0\0\0/\0\0\0\0\0\0\0" as *const u8 as *const [u8; 36])
                as *const wchar_t,
            wcslen(
                (b"f\0\0\0i\0\0\0l\0\0\0e\0\0\0:\0\0\0/\0\0\0/\0\0\0/\0\0\0\0\0\0\0" as *const u8 as *const [u8; 36])
                    as *const wchar_t,
            ) as size_t,
        ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    let charsToSkip: size_t = if php_zend_type_core::value_is_nonzero(file_two_or_more_slashes) {
        if php_zend_type_core::value_is_nonzero(file_three_or_more_slashes) {
            if php_zend_type_core::value_is_nonzero(toUnix) {
                wcslen(
                    (b"f\0\0\0i\0\0\0l\0\0\0e\0\0\0:\0\0\0/\0\0\0/\0\0\0\0\0\0\0" as *const u8 as *const [u8; 32])
                        as *const wchar_t,
                ) as size_t
            } else {
                wcslen(
                    (b"f\0\0\0i\0\0\0l\0\0\0e\0\0\0:\0\0\0/\0\0\0/\0\0\0/\0\0\0\0\0\0\0" as *const u8 as *const [u8; 36]) as *const wchar_t,
                ) as size_t
            }
        } else {
            wcslen(
                (b"f\0\0\0i\0\0\0l\0\0\0e\0\0\0:\0\0\0/\0\0\0/\0\0\0\0\0\0\0" as *const u8 as *const [u8; 32])
                    as *const wchar_t,
            ) as size_t
        }
    } else if php_zend_type_core::value_is_nonzero(file_one_or_more_slashes) && php_zend_type_core::value_is_nonzero(toUnix) {
        wcslen(
            (b"f\0\0\0i\0\0\0l\0\0\0e\0\0\0:\0\0\0\0\0\0\0" as *const u8 as *const [u8; 24]) as *const wchar_t,
        ) as size_t
    } else if php_zend_type_core::value_is_zero(toUnix) && php_zend_type_core::value_is_nonzero(file_unknown_slashes) && php_zend_type_core::value_is_zero(file_one_or_more_slashes) {
        wcslen(
            (b"f\0\0\0i\0\0\0l\0\0\0e\0\0\0:\0\0\0\0\0\0\0" as *const u8 as *const [u8; 24]) as *const wchar_t,
        ) as size_t
    } else {
        0 as size_t
    };
    let charsToCopy: size_t = (wcslen(uriString.offset(charsToSkip as isize)) as size_t)
        .wrapping_add(1 as size_t);
    let is_windows_network_with_authority: UriBool = (toUnix == URI_FALSE
        && php_zend_type_core::value_is_nonzero(file_two_or_more_slashes) && php_zend_type_core::value_is_zero(file_three_or_more_slashes))
        as ::core::ffi::c_int;
    let unescape_target: *mut wchar_t = if php_zend_type_core::value_is_nonzero(is_windows_network_with_authority) {
        filename.offset(2 as ::core::ffi::c_int as isize)
    } else {
        filename
    };
    if php_zend_type_core::value_is_nonzero(is_windows_network_with_authority) {
        *filename.offset(0 as ::core::ffi::c_int as isize) = '\\' as i32 as wchar_t;
        *filename.offset(1 as ::core::ffi::c_int as isize) = '\\' as i32 as wchar_t;
    }
    memcpy(
        unescape_target as *mut ::core::ffi::c_void,
        uriString.offset(charsToSkip as isize) as *const ::core::ffi::c_void,
        charsToCopy.wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
    );
    uriUnescapeInPlaceExW(filename, URI_FALSE, URI_BR_DONT_TOUCH);
    if php_zend_type_core::value_is_zero(toUnix) {
        let mut walker: *mut wchar_t = filename;
        while *walker.offset(0 as ::core::ffi::c_int as isize) != '\0' as i32 {
            if *walker.offset(0 as ::core::ffi::c_int as isize) == '/' as i32 {
                *walker.offset(0 as ::core::ffi::c_int as isize) = '\\' as i32
                    as wchar_t;
            }
            walker = walker.offset(1);
        }
    }
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriUnixFilenameToUriStringW(
    mut filename: *const wchar_t,
    mut uriString: *mut wchar_t,
) -> ::core::ffi::c_int {
    return uriFilenameToUriStringW(filename, uriString, URI_TRUE);
}
#[no_mangle]
pub unsafe extern "C" fn uriWindowsFilenameToUriStringW(
    mut filename: *const wchar_t,
    mut uriString: *mut wchar_t,
) -> ::core::ffi::c_int {
    return uriFilenameToUriStringW(filename, uriString, URI_FALSE);
}
#[no_mangle]
pub unsafe extern "C" fn uriUriStringToUnixFilenameW(
    mut uriString: *const wchar_t,
    mut filename: *mut wchar_t,
) -> ::core::ffi::c_int {
    return uriUriStringToFilenameW(uriString, filename, URI_TRUE);
}
#[no_mangle]
pub unsafe extern "C" fn uriUriStringToWindowsFilenameW(
    mut uriString: *const wchar_t,
    mut filename: *mut wchar_t,
) -> ::core::ffi::c_int {
    return uriUriStringToFilenameW(uriString, filename, URI_FALSE);
}
