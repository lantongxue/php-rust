use crate::ext_uri_uriparser_uri_memory::defaultMemoryManager;
use crate::ext_uri_uriparser_uri_escape::uriEscapeExA;
use php_zend_helpers::sys::{memcpy, strlen};
use crate::ext_uri_uriparser_uri_escape::uriUnescapeInPlaceExA;
use crate::ext_uri_uriparser_uri_escape::uriEscapeExW;
use crate::ext_uri_uriparser_uri_escape::uriUnescapeInPlaceExW;
extern "C" {
    fn uriMemoryManagerIsComplete(memory: *const UriMemoryManager) -> UriBool;
    fn wcslen(__s: *const wchar_t) -> ::core::ffi::c_ulong;
}
pub type UriBool = ::core::ffi::c_int;
pub type size_t = usize;
pub type wchar_t = i32;
pub type UriMemoryManagerStruct = php_zend_layout::NominalUriMemoryManager;
pub type UriFuncFree = php_zend_layout::UriFuncFree<UriMemoryManagerStruct>;
pub type UriFuncReallocarray = php_zend_layout::UriFuncReallocarray<UriMemoryManagerStruct>;
pub type UriFuncRealloc = php_zend_layout::UriFuncRealloc<UriMemoryManagerStruct>;
pub type UriFuncCalloc = php_zend_layout::UriFuncCalloc<UriMemoryManagerStruct>;
pub type UriFuncMalloc = php_zend_layout::UriFuncMalloc<UriMemoryManagerStruct>;
pub type UriMemoryManager = UriMemoryManagerStruct;
pub type UriBreakConversionEnum = ::core::ffi::c_uint;
pub const URI_BR_DONT_TOUCH: UriBreakConversionEnum = 3;
pub const URI_BR_TO_MAC: UriBreakConversionEnum = 2;
pub const URI_BR_TO_WINDOWS: UriBreakConversionEnum = 1;
pub const URI_BR_TO_UNIX: UriBreakConversionEnum = 0;
pub const URI_BR_TO_CR: UriBreakConversionEnum = 2;
pub const URI_BR_TO_CRLF: UriBreakConversionEnum = 1;
pub const URI_BR_TO_LF: UriBreakConversionEnum = 0;
pub type UriBreakConversion = UriBreakConversionEnum;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriQueryListStructA {
    pub key: *const ::core::ffi::c_char,
    pub value: *const ::core::ffi::c_char,
    pub next: *mut UriQueryListStructA,
}
pub type UriQueryListA = UriQueryListStructA;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriQueryListStructW {
    pub key: *const wchar_t,
    pub value: *const wchar_t,
    pub next: *mut UriQueryListStructW,
}
pub type UriQueryListW = UriQueryListStructW;
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const URI_TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const URI_FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URI_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URI_ERROR_NULL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const URI_ERROR_MALLOC: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const URI_ERROR_OUTPUT_TOO_LARGE: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const URI_ERROR_RANGE_INVALID: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const URI_ERROR_MEMORY_MANAGER_INCOMPLETE: ::core::ffi::c_int = 10
    as ::core::ffi::c_int;
pub const INT_MAX: ::core::ffi::c_int = __INT_MAX__;
pub const SIZE_MAX: usize = usize::MAX;

pub unsafe fn uriComposeQueryCharsRequiredExA(
    mut queryList: *const UriQueryListA,
    mut charsRequired: *mut ::core::ffi::c_int,
    mut spaceToPlus: UriBool,
    mut normalizeBreaks: UriBool,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(queryList.is_null()) || php_zend_type_core::ptr_is_absent(charsRequired.is_null()) {
        return URI_ERROR_NULL;
    }
    return uriComposeQueryEngineA(
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        queryList,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        charsRequired,
        spaceToPlus,
        normalizeBreaks,
    );
}

pub unsafe fn uriComposeQueryExA(
    mut dest: *mut ::core::ffi::c_char,
    mut queryList: *const UriQueryListA,
    mut maxChars: ::core::ffi::c_int,
    mut charsWritten: *mut ::core::ffi::c_int,
    mut spaceToPlus: UriBool,
    mut normalizeBreaks: UriBool,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(dest.is_null()) || php_zend_type_core::ptr_is_absent(queryList.is_null()) {
        return URI_ERROR_NULL;
    }
    if maxChars < 1 as ::core::ffi::c_int {
        return URI_ERROR_OUTPUT_TOO_LARGE;
    }
    return uriComposeQueryEngineA(
        dest,
        queryList,
        maxChars,
        charsWritten,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        spaceToPlus,
        normalizeBreaks,
    );
}



unsafe fn uriComposeQueryEngineA(
    mut dest: *mut ::core::ffi::c_char,
    mut queryList: *const UriQueryListA,
    mut maxChars: ::core::ffi::c_int,
    mut charsWritten: *mut ::core::ffi::c_int,
    mut charsRequired: *mut ::core::ffi::c_int,
    mut spaceToPlus: UriBool,
    mut normalizeBreaks: UriBool,
) -> ::core::ffi::c_int {
    let mut firstItem: UriBool = URI_TRUE;
    let mut ampersandLen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut write: *mut ::core::ffi::c_char = dest;
    if php_zend_type_core::ptr_is_absent(dest.is_null()) {
        *charsRequired = 0 as ::core::ffi::c_int;
    } else {
        maxChars -= 1;
    }
    while php_zend_type_core::ptr_is_present(queryList.is_null()) {
        let key: *const ::core::ffi::c_char = (*queryList).key;
        let value: *const ::core::ffi::c_char = (*queryList).value;
        let worstCase: ::core::ffi::c_int = if normalizeBreaks == URI_TRUE {
            6 as ::core::ffi::c_int
        } else {
            3 as ::core::ffi::c_int
        };
        let keyLen: size_t = if php_zend_type_core::ptr_is_absent(key.is_null()) {
            0 as size_t
        } else {
            strlen(key) as size_t
        };
        let mut keyRequiredChars: ::core::ffi::c_int = 0;
        let valueLen: size_t = if php_zend_type_core::ptr_is_absent(value.is_null()) {
            0 as size_t
        } else {
            strlen(value) as size_t
        };
        let mut valueRequiredChars: ::core::ffi::c_int = 0;
        if keyLen >= (INT_MAX as size_t).wrapping_div(worstCase as size_t)
            || valueLen >= (INT_MAX as size_t).wrapping_div(worstCase as size_t)
        {
            return URI_ERROR_OUTPUT_TOO_LARGE;
        }
        keyRequiredChars = worstCase * keyLen as ::core::ffi::c_int;
        valueRequiredChars = worstCase * valueLen as ::core::ffi::c_int;
        if php_zend_type_core::ptr_is_absent(dest.is_null()) {
            let equalSignLen: ::core::ffi::c_int = if php_zend_type_core::ptr_is_absent(value.is_null()) {
                0 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            };
            if ampersandLen > INT_MAX - keyRequiredChars
                || ampersandLen + keyRequiredChars > INT_MAX - equalSignLen
                || ampersandLen + keyRequiredChars + equalSignLen
                    > INT_MAX - valueRequiredChars
            {
                return URI_ERROR_OUTPUT_TOO_LARGE;
            }
            *charsRequired
                += ampersandLen + keyRequiredChars + equalSignLen + valueRequiredChars;
            if firstItem == URI_TRUE {
                ampersandLen = 1 as ::core::ffi::c_int;
                firstItem = URI_FALSE as UriBool;
            }
        } else {
            if write.offset_from(dest) as ::core::ffi::c_long
                + ampersandLen as ::core::ffi::c_long
                + keyRequiredChars as ::core::ffi::c_long
                > maxChars as ::core::ffi::c_long
            {
                return URI_ERROR_OUTPUT_TOO_LARGE;
            }
            if firstItem == URI_TRUE {
                ampersandLen = 1 as ::core::ffi::c_int;
                firstItem = URI_FALSE as UriBool;
            } else {
                *write.offset(0 as ::core::ffi::c_int as isize) = '&' as i32
                    as ::core::ffi::c_char;
                write = write.offset(1);
            }
            write = uriEscapeExA(
                key,
                key.offset(keyLen as isize),
                write,
                spaceToPlus,
                normalizeBreaks,
            );
            if php_zend_type_core::ptr_is_present(value.is_null()) {
                if write.offset_from(dest) as ::core::ffi::c_long
                    + 1 as ::core::ffi::c_long
                    + valueRequiredChars as ::core::ffi::c_long
                    > maxChars as ::core::ffi::c_long
                {
                    return URI_ERROR_OUTPUT_TOO_LARGE;
                }
                *write.offset(0 as ::core::ffi::c_int as isize) = '=' as i32
                    as ::core::ffi::c_char;
                write = write.offset(1);
                write = uriEscapeExA(
                    value,
                    value.offset(valueLen as isize),
                    write,
                    spaceToPlus,
                    normalizeBreaks,
                );
            }
        }
        queryList = (*queryList).next;
    }
    if php_zend_type_core::ptr_is_present(dest.is_null()) {
        *write.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32
            as ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
            let lenInChars: size_t = write.offset_from(dest) as ::core::ffi::c_long
                as size_t;
            if lenInChars > (INT_MAX - 1 as ::core::ffi::c_int) as size_t {
                return URI_ERROR_OUTPUT_TOO_LARGE;
            }
            *charsWritten = lenInChars.wrapping_add(1 as size_t) as ::core::ffi::c_int;
        }
    }
    return URI_SUCCESS;
}
unsafe fn uriAppendQueryItemA(
    mut prevNext: *mut *mut UriQueryListA,
    mut itemCount: *mut ::core::ffi::c_int,
    mut keyFirst: *const ::core::ffi::c_char,
    mut keyAfter: *const ::core::ffi::c_char,
    mut valueFirst: *const ::core::ffi::c_char,
    mut valueAfter: *const ::core::ffi::c_char,
    mut plusToSpace: UriBool,
    mut breakConversion: UriBreakConversion,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let keyLen: size_t = keyAfter.offset_from(keyFirst) as ::core::ffi::c_long as size_t;
    let valueLen: size_t = valueAfter.offset_from(valueFirst) as ::core::ffi::c_long
        as size_t;
    let mut key: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut value: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent(prevNext.is_null()) || php_zend_type_core::ptr_is_absent(itemCount.is_null()) || php_zend_type_core::ptr_is_absent(keyFirst.is_null())
        || php_zend_type_core::ptr_is_absent(keyAfter.is_null()) || keyFirst > keyAfter || valueFirst > valueAfter
        || keyFirst == keyAfter && php_zend_type_core::ptr_is_absent(valueFirst.is_null()) && php_zend_type_core::ptr_is_absent(valueAfter.is_null())
    {
        return URI_TRUE;
    }
    if *itemCount == INT_MAX {
        return URI_FALSE;
    }
    *prevNext = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        (1 as size_t).wrapping_mul(::core::mem::size_of::<UriQueryListA>() as size_t),
    ) as *mut UriQueryListA;
    if php_zend_type_core::ptr_is_absent((*prevNext).is_null()) {
        return URI_FALSE;
    }
    (**prevNext).next = ::core::ptr::null_mut::<UriQueryListStructA>();
    if keyLen > (SIZE_MAX as size_t).wrapping_sub(1 as size_t)
        || keyLen.wrapping_add(1 as size_t)
            > (SIZE_MAX as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
    {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            *prevNext as *mut ::core::ffi::c_void,
        );
        *prevNext = ::core::ptr::null_mut::<UriQueryListA>();
        return URI_FALSE;
    }
    key = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        keyLen
            .wrapping_add(1 as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
    ) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(key.is_null()) {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            *prevNext as *mut ::core::ffi::c_void,
        );
        *prevNext = ::core::ptr::null_mut::<UriQueryListA>();
        return URI_FALSE;
    }
    *key.offset(keyLen as isize) = '\0' as i32 as ::core::ffi::c_char;
    if php_zend_type_core::value_is_positive(keyLen) {
        memcpy(
            key as *mut ::core::ffi::c_void,
            keyFirst as *const ::core::ffi::c_void,
            keyLen.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
        );
        uriUnescapeInPlaceExA(key, plusToSpace, breakConversion);
    }
    (**prevNext).key = key;
    if php_zend_type_core::ptr_is_present(valueFirst.is_null()) {
        if valueLen > (SIZE_MAX as size_t).wrapping_sub(1 as size_t)
            || valueLen.wrapping_add(1 as size_t)
                > (SIZE_MAX as usize)
                    .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
        {
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                key as *mut ::core::ffi::c_void,
            );
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                *prevNext as *mut ::core::ffi::c_void,
            );
            *prevNext = ::core::ptr::null_mut::<UriQueryListA>();
            return URI_FALSE;
        }
        value = (*memory)
            .malloc
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            valueLen
                .wrapping_add(1 as size_t)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
        ) as *mut ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(value.is_null()) {
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                key as *mut ::core::ffi::c_void,
            );
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                *prevNext as *mut ::core::ffi::c_void,
            );
            *prevNext = ::core::ptr::null_mut::<UriQueryListA>();
            return URI_FALSE;
        }
        *value.offset(valueLen as isize) = '\0' as i32 as ::core::ffi::c_char;
        if php_zend_type_core::value_is_positive(valueLen) {
            memcpy(
                value as *mut ::core::ffi::c_void,
                valueFirst as *const ::core::ffi::c_void,
                valueLen
                    .wrapping_mul(
                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                    ),
            );
            uriUnescapeInPlaceExA(value, plusToSpace, breakConversion);
        }
        (**prevNext).value = value;
    } else {
        value = ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    (**prevNext).value = value;
    *itemCount += 1;
    return URI_TRUE;
}

pub unsafe fn uriFreeQueryListMmA(
    mut queryList: *mut UriQueryListA,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    while php_zend_type_core::ptr_is_present(queryList.is_null()) {
        let mut nextBackup: *mut UriQueryListA = (*queryList).next as *mut UriQueryListA;
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*queryList).key as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        );
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*queryList).value as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        );
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            queryList as *mut ::core::ffi::c_void,
        );
        queryList = nextBackup;
    }
    return URI_SUCCESS;
}




pub unsafe fn uriComposeQueryCharsRequiredExW(
    mut queryList: *const UriQueryListW,
    mut charsRequired: *mut ::core::ffi::c_int,
    mut spaceToPlus: UriBool,
    mut normalizeBreaks: UriBool,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(queryList.is_null()) || php_zend_type_core::ptr_is_absent(charsRequired.is_null()) {
        return URI_ERROR_NULL;
    }
    return uriComposeQueryEngineW(
        ::core::ptr::null_mut::<wchar_t>(),
        queryList,
        0 as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        charsRequired,
        spaceToPlus,
        normalizeBreaks,
    );
}

pub unsafe fn uriComposeQueryExW(
    mut dest: *mut wchar_t,
    mut queryList: *const UriQueryListW,
    mut maxChars: ::core::ffi::c_int,
    mut charsWritten: *mut ::core::ffi::c_int,
    mut spaceToPlus: UriBool,
    mut normalizeBreaks: UriBool,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(dest.is_null()) || php_zend_type_core::ptr_is_absent(queryList.is_null()) {
        return URI_ERROR_NULL;
    }
    if maxChars < 1 as ::core::ffi::c_int {
        return URI_ERROR_OUTPUT_TOO_LARGE;
    }
    return uriComposeQueryEngineW(
        dest,
        queryList,
        maxChars,
        charsWritten,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        spaceToPlus,
        normalizeBreaks,
    );
}



unsafe fn uriComposeQueryEngineW(
    mut dest: *mut wchar_t,
    mut queryList: *const UriQueryListW,
    mut maxChars: ::core::ffi::c_int,
    mut charsWritten: *mut ::core::ffi::c_int,
    mut charsRequired: *mut ::core::ffi::c_int,
    mut spaceToPlus: UriBool,
    mut normalizeBreaks: UriBool,
) -> ::core::ffi::c_int {
    let mut firstItem: UriBool = URI_TRUE;
    let mut ampersandLen: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut write: *mut wchar_t = dest;
    if php_zend_type_core::ptr_is_absent(dest.is_null()) {
        *charsRequired = 0 as ::core::ffi::c_int;
    } else {
        maxChars -= 1;
    }
    while php_zend_type_core::ptr_is_present(queryList.is_null()) {
        let key: *const wchar_t = (*queryList).key;
        let value: *const wchar_t = (*queryList).value;
        let worstCase: ::core::ffi::c_int = if normalizeBreaks == URI_TRUE {
            6 as ::core::ffi::c_int
        } else {
            3 as ::core::ffi::c_int
        };
        let keyLen: size_t = if php_zend_type_core::ptr_is_absent(key.is_null()) {
            0 as size_t
        } else {
            wcslen(key) as size_t
        };
        let mut keyRequiredChars: ::core::ffi::c_int = 0;
        let valueLen: size_t = if php_zend_type_core::ptr_is_absent(value.is_null()) {
            0 as size_t
        } else {
            wcslen(value) as size_t
        };
        let mut valueRequiredChars: ::core::ffi::c_int = 0;
        if keyLen >= (INT_MAX as size_t).wrapping_div(worstCase as size_t)
            || valueLen >= (INT_MAX as size_t).wrapping_div(worstCase as size_t)
        {
            return URI_ERROR_OUTPUT_TOO_LARGE;
        }
        keyRequiredChars = worstCase * keyLen as ::core::ffi::c_int;
        valueRequiredChars = worstCase * valueLen as ::core::ffi::c_int;
        if php_zend_type_core::ptr_is_absent(dest.is_null()) {
            let equalSignLen: ::core::ffi::c_int = if php_zend_type_core::ptr_is_absent(value.is_null()) {
                0 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            };
            if ampersandLen > INT_MAX - keyRequiredChars
                || ampersandLen + keyRequiredChars > INT_MAX - equalSignLen
                || ampersandLen + keyRequiredChars + equalSignLen
                    > INT_MAX - valueRequiredChars
            {
                return URI_ERROR_OUTPUT_TOO_LARGE;
            }
            *charsRequired
                += ampersandLen + keyRequiredChars + equalSignLen + valueRequiredChars;
            if firstItem == URI_TRUE {
                ampersandLen = 1 as ::core::ffi::c_int;
                firstItem = URI_FALSE as UriBool;
            }
        } else {
            if write.offset_from(dest) as ::core::ffi::c_long
                + ampersandLen as ::core::ffi::c_long
                + keyRequiredChars as ::core::ffi::c_long
                > maxChars as ::core::ffi::c_long
            {
                return URI_ERROR_OUTPUT_TOO_LARGE;
            }
            if firstItem == URI_TRUE {
                ampersandLen = 1 as ::core::ffi::c_int;
                firstItem = URI_FALSE as UriBool;
            } else {
                *write.offset(0 as ::core::ffi::c_int as isize) = '&' as i32 as wchar_t;
                write = write.offset(1);
            }
            write = uriEscapeExW(
                key,
                key.offset(keyLen as isize),
                write,
                spaceToPlus,
                normalizeBreaks,
            );
            if php_zend_type_core::ptr_is_present(value.is_null()) {
                if write.offset_from(dest) as ::core::ffi::c_long
                    + 1 as ::core::ffi::c_long
                    + valueRequiredChars as ::core::ffi::c_long
                    > maxChars as ::core::ffi::c_long
                {
                    return URI_ERROR_OUTPUT_TOO_LARGE;
                }
                *write.offset(0 as ::core::ffi::c_int as isize) = '=' as i32 as wchar_t;
                write = write.offset(1);
                write = uriEscapeExW(
                    value,
                    value.offset(valueLen as isize),
                    write,
                    spaceToPlus,
                    normalizeBreaks,
                );
            }
        }
        queryList = (*queryList).next;
    }
    if php_zend_type_core::ptr_is_present(dest.is_null()) {
        *write.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as wchar_t;
        if php_zend_type_core::ptr_is_present(charsWritten.is_null()) {
            let lenInChars: size_t = write.offset_from(dest) as ::core::ffi::c_long
                as size_t;
            if lenInChars > (INT_MAX - 1 as ::core::ffi::c_int) as size_t {
                return URI_ERROR_OUTPUT_TOO_LARGE;
            }
            *charsWritten = lenInChars.wrapping_add(1 as size_t) as ::core::ffi::c_int;
        }
    }
    return URI_SUCCESS;
}
unsafe fn uriAppendQueryItemW(
    mut prevNext: *mut *mut UriQueryListW,
    mut itemCount: *mut ::core::ffi::c_int,
    mut keyFirst: *const wchar_t,
    mut keyAfter: *const wchar_t,
    mut valueFirst: *const wchar_t,
    mut valueAfter: *const wchar_t,
    mut plusToSpace: UriBool,
    mut breakConversion: UriBreakConversion,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let keyLen: size_t = keyAfter.offset_from(keyFirst) as ::core::ffi::c_long as size_t;
    let valueLen: size_t = valueAfter.offset_from(valueFirst) as ::core::ffi::c_long
        as size_t;
    let mut key: *mut wchar_t = ::core::ptr::null_mut::<wchar_t>();
    let mut value: *mut wchar_t = ::core::ptr::null_mut::<wchar_t>();
    if php_zend_type_core::ptr_is_absent(prevNext.is_null()) || php_zend_type_core::ptr_is_absent(itemCount.is_null()) || php_zend_type_core::ptr_is_absent(keyFirst.is_null())
        || php_zend_type_core::ptr_is_absent(keyAfter.is_null()) || keyFirst > keyAfter || valueFirst > valueAfter
        || keyFirst == keyAfter && php_zend_type_core::ptr_is_absent(valueFirst.is_null()) && php_zend_type_core::ptr_is_absent(valueAfter.is_null())
    {
        return URI_TRUE;
    }
    if *itemCount == INT_MAX {
        return URI_FALSE;
    }
    *prevNext = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        (1 as size_t).wrapping_mul(::core::mem::size_of::<UriQueryListW>() as size_t),
    ) as *mut UriQueryListW;
    if php_zend_type_core::ptr_is_absent((*prevNext).is_null()) {
        return URI_FALSE;
    }
    (**prevNext).next = ::core::ptr::null_mut::<UriQueryListStructW>();
    if keyLen > (SIZE_MAX as size_t).wrapping_sub(1 as size_t)
        || keyLen.wrapping_add(1 as size_t)
            > (SIZE_MAX as usize)
                .wrapping_div(::core::mem::size_of::<wchar_t>() as usize)
    {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            *prevNext as *mut ::core::ffi::c_void,
        );
        *prevNext = ::core::ptr::null_mut::<UriQueryListW>();
        return URI_FALSE;
    }
    key = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        keyLen
            .wrapping_add(1 as size_t)
            .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
    ) as *mut wchar_t;
    if php_zend_type_core::ptr_is_absent(key.is_null()) {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            *prevNext as *mut ::core::ffi::c_void,
        );
        *prevNext = ::core::ptr::null_mut::<UriQueryListW>();
        return URI_FALSE;
    }
    *key.offset(keyLen as isize) = '\0' as i32 as wchar_t;
    if php_zend_type_core::value_is_positive(keyLen) {
        memcpy(
            key as *mut ::core::ffi::c_void,
            keyFirst as *const ::core::ffi::c_void,
            keyLen.wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
        );
        uriUnescapeInPlaceExW(key, plusToSpace, breakConversion);
    }
    (**prevNext).key = key;
    if php_zend_type_core::ptr_is_present(valueFirst.is_null()) {
        if valueLen > (SIZE_MAX as size_t).wrapping_sub(1 as size_t)
            || valueLen.wrapping_add(1 as size_t)
                > (SIZE_MAX as usize)
                    .wrapping_div(::core::mem::size_of::<wchar_t>() as usize)
        {
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                key as *mut ::core::ffi::c_void,
            );
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                *prevNext as *mut ::core::ffi::c_void,
            );
            *prevNext = ::core::ptr::null_mut::<UriQueryListW>();
            return URI_FALSE;
        }
        value = (*memory)
            .malloc
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            valueLen
                .wrapping_add(1 as size_t)
                .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
        ) as *mut wchar_t;
        if php_zend_type_core::ptr_is_absent(value.is_null()) {
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                key as *mut ::core::ffi::c_void,
            );
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                *prevNext as *mut ::core::ffi::c_void,
            );
            *prevNext = ::core::ptr::null_mut::<UriQueryListW>();
            return URI_FALSE;
        }
        *value.offset(valueLen as isize) = '\0' as i32 as wchar_t;
        if php_zend_type_core::value_is_positive(valueLen) {
            memcpy(
                value as *mut ::core::ffi::c_void,
                valueFirst as *const ::core::ffi::c_void,
                valueLen.wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
            );
            uriUnescapeInPlaceExW(value, plusToSpace, breakConversion);
        }
        (**prevNext).value = value;
    } else {
        value = ::core::ptr::null_mut::<wchar_t>();
    }
    (**prevNext).value = value;
    *itemCount += 1;
    return URI_TRUE;
}

pub unsafe fn uriFreeQueryListMmW(
    mut queryList: *mut UriQueryListW,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    while php_zend_type_core::ptr_is_present(queryList.is_null()) {
        let mut nextBackup: *mut UriQueryListW = (*queryList).next as *mut UriQueryListW;
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*queryList).key as *mut wchar_t as *mut ::core::ffi::c_void,
        );
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*queryList).value as *mut wchar_t as *mut ::core::ffi::c_void,
        );
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            queryList as *mut ::core::ffi::c_void,
        );
        queryList = nextBackup;
    }
    return URI_SUCCESS;
}



pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
