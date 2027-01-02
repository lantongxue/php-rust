unsafe extern "C" {
    safe fn uriStackToOctet(parser: *mut UriIp4Parser, octet: *mut ::core::ffi::c_uchar);
    safe fn uriPushToStack(parser: *mut UriIp4Parser, digit: ::core::ffi::c_uchar);
}
pub type wchar_t = i32;
pub type UriIp4Parser = UriIp4ParserStruct;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriIp4ParserStruct {
    pub stackCount: ::core::ffi::c_uchar,
    pub stackOne: ::core::ffi::c_uchar,
    pub stackTwo: ::core::ffi::c_uchar,
    pub stackThree: ::core::ffi::c_uchar,
}
pub const URI_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URI_ERROR_SYNTAX: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub fn uriParseIpFourAddressA(
    mut octetOutput: *mut ::core::ffi::c_uchar,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    unsafe {
    let mut after: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut parser: UriIp4Parser = UriIp4ParserStruct {
        stackCount: 0,
        stackOne: 0,
        stackTwo: 0,
        stackThree: 0,
    };
    if php_zend_type_core::ptr_is_absent(octetOutput.is_null()) || php_zend_type_core::ptr_is_absent(first.is_null()) || afterLast <= first {
        return URI_ERROR_SYNTAX;
    }
    parser.stackCount = 0 as ::core::ffi::c_uchar;
    after = uriParseDecOctetA(&raw mut parser, first, afterLast);
    if php_zend_type_core::ptr_is_absent(after.is_null()) || after >= afterLast
        || *after as ::core::ffi::c_int != '.' as i32
    {
        return URI_ERROR_SYNTAX;
    }
    uriStackToOctet(&raw mut parser, octetOutput);
    after = uriParseDecOctetA(
        &raw mut parser,
        after.offset(1 as ::core::ffi::c_int as isize),
        afterLast,
    );
    if php_zend_type_core::ptr_is_absent(after.is_null()) || after >= afterLast
        || *after as ::core::ffi::c_int != '.' as i32
    {
        return URI_ERROR_SYNTAX;
    }
    uriStackToOctet(
        &raw mut parser,
        octetOutput.offset(1 as ::core::ffi::c_int as isize),
    );
    after = uriParseDecOctetA(
        &raw mut parser,
        after.offset(1 as ::core::ffi::c_int as isize),
        afterLast,
    );
    if php_zend_type_core::ptr_is_absent(after.is_null()) || after >= afterLast
        || *after as ::core::ffi::c_int != '.' as i32
    {
        return URI_ERROR_SYNTAX;
    }
    uriStackToOctet(
        &raw mut parser,
        octetOutput.offset(2 as ::core::ffi::c_int as isize),
    );
    after = uriParseDecOctetA(
        &raw mut parser,
        after.offset(1 as ::core::ffi::c_int as isize),
        afterLast,
    );
    if after != afterLast {
        return URI_ERROR_SYNTAX;
    }
    uriStackToOctet(
        &raw mut parser,
        octetOutput.offset(3 as ::core::ffi::c_int as isize),
    );
    return URI_SUCCESS;
    }
}
#[inline]
fn uriParseDecOctetA(
    mut parser: *mut UriIp4Parser,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
    if first >= afterLast {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    match *first as ::core::ffi::c_int {
        48 => {
            uriPushToStack(parser, 0 as ::core::ffi::c_uchar);
            return first.offset(1 as ::core::ffi::c_int as isize);
        }
        49 => {
            uriPushToStack(parser, 1 as ::core::ffi::c_uchar);
            return uriParseDecOctetOneA(
                parser,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
            );
        }
        50 => {
            uriPushToStack(parser, 2 as ::core::ffi::c_uchar);
            return uriParseDecOctetTwoA(
                parser,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
            );
        }
        51 | 52 | 53 | 54 | 55 | 56 | 57 => {
            uriPushToStack(
                parser,
                (9 as ::core::ffi::c_int + *first as ::core::ffi::c_int - '9' as i32)
                    as ::core::ffi::c_uchar,
            );
            return uriParseDecOctetThreeA(
                parser,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
            );
        }
        _ => return ::core::ptr::null::<::core::ffi::c_char>(),
    };
    }
}
#[inline]
fn uriParseDecOctetOneA(
    mut parser: *mut UriIp4Parser,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
    if first >= afterLast {
        return afterLast;
    }
    match *first as ::core::ffi::c_int {
        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
            uriPushToStack(
                parser,
                (9 as ::core::ffi::c_int + *first as ::core::ffi::c_int - '9' as i32)
                    as ::core::ffi::c_uchar,
            );
            return uriParseDecOctetThreeA(
                parser,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
            );
        }
        _ => return first,
    };
    }
}
#[inline]
fn uriParseDecOctetTwoA(
    mut parser: *mut UriIp4Parser,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
    if first >= afterLast {
        return afterLast;
    }
    match *first as ::core::ffi::c_int {
        48 | 49 | 50 | 51 | 52 => {
            uriPushToStack(
                parser,
                (9 as ::core::ffi::c_int + *first as ::core::ffi::c_int - '9' as i32)
                    as ::core::ffi::c_uchar,
            );
            return uriParseDecOctetThreeA(
                parser,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
            );
        }
        53 => {
            uriPushToStack(parser, 5 as ::core::ffi::c_uchar);
            return uriParseDecOctetFourA(
                parser,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
            );
        }
        54 | 55 | 56 | 57 => {
            uriPushToStack(
                parser,
                (9 as ::core::ffi::c_int + *first as ::core::ffi::c_int - '9' as i32)
                    as ::core::ffi::c_uchar,
            );
            return first.offset(1 as ::core::ffi::c_int as isize);
        }
        _ => return first,
    };
    }
}
#[inline]
fn uriParseDecOctetThreeA(
    mut parser: *mut UriIp4Parser,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
    if first >= afterLast {
        return afterLast;
    }
    match *first as ::core::ffi::c_int {
        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
            uriPushToStack(
                parser,
                (9 as ::core::ffi::c_int + *first as ::core::ffi::c_int - '9' as i32)
                    as ::core::ffi::c_uchar,
            );
            return first.offset(1 as ::core::ffi::c_int as isize);
        }
        _ => return first,
    };
    }
}
#[inline]
fn uriParseDecOctetFourA(
    mut parser: *mut UriIp4Parser,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    unsafe {
    if first >= afterLast {
        return afterLast;
    }
    match *first as ::core::ffi::c_int {
        48 | 49 | 50 | 51 | 52 | 53 => {
            uriPushToStack(
                parser,
                (9 as ::core::ffi::c_int + *first as ::core::ffi::c_int - '9' as i32)
                    as ::core::ffi::c_uchar,
            );
            return first.offset(1 as ::core::ffi::c_int as isize);
        }
        _ => return first,
    };
    }
}
pub fn uriParseIpFourAddressW(
    mut octetOutput: *mut ::core::ffi::c_uchar,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> ::core::ffi::c_int {
    unsafe {
    let mut after: *const wchar_t = ::core::ptr::null::<wchar_t>();
    let mut parser: UriIp4Parser = UriIp4ParserStruct {
        stackCount: 0,
        stackOne: 0,
        stackTwo: 0,
        stackThree: 0,
    };
    if php_zend_type_core::ptr_is_absent(octetOutput.is_null()) || php_zend_type_core::ptr_is_absent(first.is_null()) || afterLast <= first {
        return URI_ERROR_SYNTAX;
    }
    parser.stackCount = 0 as ::core::ffi::c_uchar;
    after = uriParseDecOctetW(&raw mut parser, first, afterLast);
    if php_zend_type_core::ptr_is_absent(after.is_null()) || after >= afterLast || *after != '.' as i32 {
        return URI_ERROR_SYNTAX;
    }
    uriStackToOctet(&raw mut parser, octetOutput);
    after = uriParseDecOctetW(
        &raw mut parser,
        after.offset(1 as ::core::ffi::c_int as isize),
        afterLast,
    );
    if php_zend_type_core::ptr_is_absent(after.is_null()) || after >= afterLast || *after != '.' as i32 {
        return URI_ERROR_SYNTAX;
    }
    uriStackToOctet(
        &raw mut parser,
        octetOutput.offset(1 as ::core::ffi::c_int as isize),
    );
    after = uriParseDecOctetW(
        &raw mut parser,
        after.offset(1 as ::core::ffi::c_int as isize),
        afterLast,
    );
    if php_zend_type_core::ptr_is_absent(after.is_null()) || after >= afterLast || *after != '.' as i32 {
        return URI_ERROR_SYNTAX;
    }
    uriStackToOctet(
        &raw mut parser,
        octetOutput.offset(2 as ::core::ffi::c_int as isize),
    );
    after = uriParseDecOctetW(
        &raw mut parser,
        after.offset(1 as ::core::ffi::c_int as isize),
        afterLast,
    );
    if after != afterLast {
        return URI_ERROR_SYNTAX;
    }
    uriStackToOctet(
        &raw mut parser,
        octetOutput.offset(3 as ::core::ffi::c_int as isize),
    );
    return URI_SUCCESS;
    }
}
#[inline]
fn uriParseDecOctetW(
    mut parser: *mut UriIp4Parser,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> *const wchar_t {
    unsafe {
    if first >= afterLast {
        return ::core::ptr::null::<wchar_t>();
    }
    match *first {
        48 => {
            uriPushToStack(parser, 0 as ::core::ffi::c_uchar);
            return first.offset(1 as ::core::ffi::c_int as isize);
        }
        49 => {
            uriPushToStack(parser, 1 as ::core::ffi::c_uchar);
            return uriParseDecOctetOneW(
                parser,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
            );
        }
        50 => {
            uriPushToStack(parser, 2 as ::core::ffi::c_uchar);
            return uriParseDecOctetTwoW(
                parser,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
            );
        }
        51 | 52 | 53 | 54 | 55 | 56 | 57 => {
            uriPushToStack(
                parser,
                (9 as wchar_t).wrapping_add(*first).wrapping_sub('9' as i32)
                    as ::core::ffi::c_uchar,
            );
            return uriParseDecOctetThreeW(
                parser,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
            );
        }
        _ => return ::core::ptr::null::<wchar_t>(),
    };
    }
}
#[inline]
fn uriParseDecOctetOneW(
    mut parser: *mut UriIp4Parser,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> *const wchar_t {
    unsafe {
    if first >= afterLast {
        return afterLast;
    }
    match *first {
        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
            uriPushToStack(
                parser,
                (9 as wchar_t).wrapping_add(*first).wrapping_sub('9' as i32)
                    as ::core::ffi::c_uchar,
            );
            return uriParseDecOctetThreeW(
                parser,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
            );
        }
        _ => return first,
    };
    }
}
#[inline]
fn uriParseDecOctetTwoW(
    mut parser: *mut UriIp4Parser,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> *const wchar_t {
    unsafe {
    if first >= afterLast {
        return afterLast;
    }
    match *first {
        48 | 49 | 50 | 51 | 52 => {
            uriPushToStack(
                parser,
                (9 as wchar_t).wrapping_add(*first).wrapping_sub('9' as i32)
                    as ::core::ffi::c_uchar,
            );
            return uriParseDecOctetThreeW(
                parser,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
            );
        }
        53 => {
            uriPushToStack(parser, 5 as ::core::ffi::c_uchar);
            return uriParseDecOctetFourW(
                parser,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
            );
        }
        54 | 55 | 56 | 57 => {
            uriPushToStack(
                parser,
                (9 as wchar_t).wrapping_add(*first).wrapping_sub('9' as i32)
                    as ::core::ffi::c_uchar,
            );
            return first.offset(1 as ::core::ffi::c_int as isize);
        }
        _ => return first,
    };
    }
}
#[inline]
fn uriParseDecOctetThreeW(
    mut parser: *mut UriIp4Parser,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> *const wchar_t {
    unsafe {
    if first >= afterLast {
        return afterLast;
    }
    match *first {
        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
            uriPushToStack(
                parser,
                (9 as wchar_t).wrapping_add(*first).wrapping_sub('9' as i32)
                    as ::core::ffi::c_uchar,
            );
            return first.offset(1 as ::core::ffi::c_int as isize);
        }
        _ => return first,
    };
    }
}
#[inline]
fn uriParseDecOctetFourW(
    mut parser: *mut UriIp4Parser,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> *const wchar_t {
    unsafe {
    if first >= afterLast {
        return afterLast;
    }
    match *first {
        48 | 49 | 50 | 51 | 52 | 53 => {
            uriPushToStack(
                parser,
                (9 as wchar_t).wrapping_add(*first).wrapping_sub('9' as i32)
                    as ::core::ffi::c_uchar,
            );
            return first.offset(1 as ::core::ffi::c_int as isize);
        }
        _ => return first,
    };
    }
}
