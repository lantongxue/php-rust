use php_zend_helpers::OffsetFromExt as _;
use crate::ext_uri_uriparser_uri_common::uriEnsureThatPathIsNotMistakenForHostA;
use crate::ext_uri_uriparser_uri_common::uriEnsureThatPathIsNotMistakenForHostW;
use crate::ext_uri_uriparser_uri_common::uriFixPathNoSchemeA;
use crate::ext_uri_uriparser_uri_common::uriFixPathNoSchemeW;
use crate::ext_uri_uriparser_uri_common::uriFreeUriPathA;
use crate::ext_uri_uriparser_uri_common::uriFreeUriPathW;
use crate::ext_uri_uriparser_uri_common::uriHasHostW;
use crate::ext_uri_uriparser_uri_memory::uriMemoryManagerIsComplete;
use crate::ext_uri_uriparser_uri_normalize::uriMakeOwnerMmA;
use crate::ext_uri_uriparser_uri_normalize::uriMakeOwnerMmW;
use crate::ext_uri_uriparser_uri_parse::uriFreeUriMembersMmA;
use crate::ext_uri_uriparser_uri_parse::uriFreeUriMembersMmW;
use crate::ext_uri_uriparser_uri_parse::uriParseSingleUriExMmA;
use crate::ext_uri_uriparser_uri_parse::uriParseSingleUriExMmW;
use crate::ext_uri_uriparser_uri_memory::defaultMemoryManager;
use crate::ext_uri_uriparser_uri_common::uriHasHostA;
use php_zend_helpers::sys::{memcpy};
unsafe extern "C" {














}
pub type UriBool = ::core::ffi::c_int;
pub type size_t = usize;
pub type wchar_t = i32;
pub type UriIp4Struct = php_zend_layout::Uriip4struct;
pub type UriIp4 = UriIp4Struct;
pub type UriIp6Struct = php_zend_layout::Uriip6struct;
pub type UriIp6 = UriIp6Struct;
pub type UriMemoryManagerStruct = php_zend_layout::NominalUriMemoryManager;
pub type UriFuncFree = php_zend_layout::UriFuncFree<UriMemoryManagerStruct>;
pub type UriFuncReallocarray = php_zend_layout::UriFuncReallocarray<UriMemoryManagerStruct>;
pub type UriFuncRealloc = php_zend_layout::UriFuncRealloc<UriMemoryManagerStruct>;
pub type UriFuncCalloc = php_zend_layout::UriFuncCalloc<UriMemoryManagerStruct>;
pub type UriFuncMalloc = php_zend_layout::UriFuncMalloc<UriMemoryManagerStruct>;
pub type UriMemoryManager = UriMemoryManagerStruct;
pub type UriTextRangeStructA = php_zend_layout::Uritextrangestructa;
pub type UriTextRangeA = UriTextRangeStructA;
pub type UriPathSegmentStructA = php_zend_layout::Uripathsegmentstructa<UriTextRangeA>;
pub type UriPathSegmentA = UriPathSegmentStructA;
pub type UriHostDataStructA = php_zend_layout::Urihostdatastructa<UriIp4, UriIp6, UriTextRangeA>;
pub type UriHostDataA = UriHostDataStructA;
pub type UriUriStructA = php_zend_layout::Uriuristructa<UriTextRangeA, UriHostDataA, UriPathSegmentA, UriBool>;
pub type UriUriA = UriUriStructA;
pub type UriTextRangeStructW = php_zend_layout::Uritextrangestructw<wchar_t>;
pub type UriTextRangeW = UriTextRangeStructW;
pub type UriPathSegmentStructW = php_zend_layout::Uripathsegmentstructw<UriTextRangeW>;
pub type UriPathSegmentW = UriPathSegmentStructW;
pub type UriHostDataStructW = php_zend_layout::Urihostdatastructw<UriIp4, UriIp6, UriTextRangeW>;
pub type UriHostDataW = UriHostDataStructW;
pub type UriUriStructW = php_zend_layout::Uriuristructw<UriTextRangeW, UriHostDataW, UriPathSegmentW, UriBool>;
pub type UriUriW = UriUriStructW;
pub const URI_TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const URI_FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URI_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URI_ERROR_SYNTAX: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const URI_ERROR_NULL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const URI_ERROR_MALLOC: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const URI_ERROR_MEMORY_MANAGER_INCOMPLETE: ::core::ffi::c_int = 10
    as ::core::ffi::c_int;
pub fn uriIsWellFormedPathA(
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut hasHost: UriBool,
) -> UriBool {
    unsafe {
    if php_zend_type_core::ptr_is_absent(first.is_null()) || php_zend_type_core::ptr_is_absent(afterLast.is_null()) {
        return URI_FALSE;
    }
    if hasHost == URI_TRUE
        && (first >= afterLast
            || *first.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != '/' as i32)
    {
        return URI_FALSE;
    }
    while first < afterLast {
        match *first.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int {
            37 => {
                if (afterLast.c_offset_from(first) as ::core::ffi::c_long)
                    < 3 as ::core::ffi::c_long
                {
                    return URI_FALSE;
                }
                match *first.offset(1 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                {
                    48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98 | 99 | 100
                    | 101 | 102 | 65 | 66 | 67 | 68 | 69 | 70 => {}
                    _ => return URI_FALSE,
                }
                match *first.offset(2 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                {
                    48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98 | 99 | 100
                    | 101 | 102 | 65 | 66 | 67 | 68 | 69 | 70 => {}
                    _ => return URI_FALSE,
                }
                first = first.offset(2 as ::core::ffi::c_int as isize);
            }
            65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104
            | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111
            | 79 | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118
            | 86 | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52
            | 53 | 54 | 55 | 56 | 57 | 45 | 46 | 95 | 126 | 33 | 36 | 38 | 39 | 40 | 41
            | 42 | 43 | 44 | 59 | 61 | 58 | 64 | 47 => {}
            _ => return URI_FALSE,
        }
        first = first.offset(1);
    }
    return URI_TRUE;
    }
}
fn uriDropEmptyFirstPathSegmentA(
    mut uri: *mut UriUriA,
    mut memory: *mut UriMemoryManager,
) {
    let originalHead: *mut UriPathSegmentA = php_zend_helpers::ptr_mut(uri).pathHead;
    php_zend_helpers::ptr_mut(uri).pathHead = php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(uri).pathHead).next as *mut UriPathSegmentA;
    php_zend_helpers::ptr_mut(originalHead).text.first = ::core::ptr::null::<::core::ffi::c_char>();
    php_zend_helpers::ptr_mut(originalHead).text.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
    (php_zend_helpers::ptr_read(memory))
        .free
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        originalHead as *mut ::core::ffi::c_void,
    );
    }
fn uriTransformEmptyLeadPathSegmentsA(
    mut uri: *mut UriUriA,
    mut memory: *mut UriMemoryManager,
) {
    if uriHasHostA(uri) == URI_TRUE || php_zend_type_core::ptr_is_absent(php_zend_helpers::ptr_mut(uri).pathHead.is_null())
        || php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(uri).pathHead).text.first != php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(uri).pathHead).text.afterLast
    {
        return;
    }
    uriDropEmptyFirstPathSegmentA(uri, memory);
    php_zend_helpers::ptr_mut(uri).absolutePath = URI_TRUE as UriBool;
    }
fn uriInternalSetPathA(
    mut destUri: *mut UriUriA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    unsafe {
    if uriHasHostA(destUri) == URI_TRUE {
        first = first.offset(1);
    } else if first == afterLast {
        return URI_SUCCESS
    }
    let inputLenChars: size_t = afterLast.c_offset_from(first) as ::core::ffi::c_long
        as size_t;
    let MAX_SIZE_T: size_t = -(1 as ::core::ffi::c_int) as size_t;
    if MAX_SIZE_T.wrapping_sub(inputLenChars)
        < (3 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t
    {
        return URI_ERROR_MALLOC;
    }
    let candidateLenChars: size_t = (3 as size_t).wrapping_add(inputLenChars);
    if MAX_SIZE_T.wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as size_t)
        < candidateLenChars.wrapping_add(1 as size_t)
    {
        return URI_ERROR_MALLOC;
    }
    let candidate: *mut ::core::ffi::c_char = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        candidateLenChars
            .wrapping_add(1 as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
    ) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(candidate.is_null()) {
        return URI_ERROR_MALLOC;
    }
    memcpy(
        candidate as *mut ::core::ffi::c_void,
        b"///\0" as *const u8 as *const ::core::ffi::c_char
            as *const ::core::ffi::c_void,
        (3 as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
    );
    memcpy(
        candidate.offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        first as *const ::core::ffi::c_void,
        inputLenChars
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
    );
    *candidate.offset((3 as size_t).wrapping_add(inputLenChars) as isize) = '\0' as i32
        as ::core::ffi::c_char;
    let mut tempUri: UriUriA = UriUriStructA {
        scheme: UriTextRangeStructA {
            first: ::core::ptr::null::<::core::ffi::c_char>(),
            afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        userInfo: UriTextRangeStructA {
            first: ::core::ptr::null::<::core::ffi::c_char>(),
            afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        hostText: UriTextRangeStructA {
            first: ::core::ptr::null::<::core::ffi::c_char>(),
            afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        hostData: UriHostDataStructA {
            ip4: ::core::ptr::null_mut::<UriIp4>(),
            ip6: ::core::ptr::null_mut::<UriIp6>(),
            ipFuture: UriTextRangeStructA {
                first: ::core::ptr::null::<::core::ffi::c_char>(),
                afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
            },
        },
        portText: UriTextRangeStructA {
            first: ::core::ptr::null::<::core::ffi::c_char>(),
            afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        pathHead: ::core::ptr::null_mut::<UriPathSegmentA>(),
        pathTail: ::core::ptr::null_mut::<UriPathSegmentA>(),
        query: UriTextRangeStructA {
            first: ::core::ptr::null::<::core::ffi::c_char>(),
            afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        fragment: UriTextRangeStructA {
            first: ::core::ptr::null::<::core::ffi::c_char>(),
            afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        absolutePath: 0,
        owner: 0,
        reserved: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut res: ::core::ffi::c_int = uriParseSingleUriExMmA(
        &raw mut tempUri,
        candidate,
        candidate.offset(candidateLenChars as isize),
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
        memory,
    );
    if res != URI_SUCCESS {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            candidate as *mut ::core::ffi::c_void,
        );
        return res;
    }
    res = uriMakeOwnerMmA(&raw mut tempUri, memory);
    if res != URI_SUCCESS {
        uriFreeUriMembersMmA(&raw mut tempUri, memory);
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            candidate as *mut ::core::ffi::c_void,
        );
        return res;
    }
    (*destUri).pathHead = tempUri.pathHead;
    (*destUri).pathTail = tempUri.pathTail;
    (*destUri).absolutePath = URI_FALSE as UriBool;
    tempUri.pathHead = ::core::ptr::null_mut::<UriPathSegmentA>();
    tempUri.pathTail = ::core::ptr::null_mut::<UriPathSegmentA>();
    uriFreeUriMembersMmA(&raw mut tempUri, memory);
    (*memory)
        .free
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, candidate as *mut ::core::ffi::c_void);
    uriTransformEmptyLeadPathSegmentsA(destUri, memory);
    let mut success: UriBool = uriFixPathNoSchemeA(destUri, memory);
    if success == URI_FALSE {
        return URI_ERROR_MALLOC;
    }
    success = uriEnsureThatPathIsNotMistakenForHostA(destUri, memory);
    if success == URI_FALSE {
        return URI_ERROR_MALLOC;
    }
    return URI_SUCCESS;
    }
}
pub fn uriSetPathMmA(
    mut uri: *mut UriUriA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(uri.is_null())
        || (first == NULL as *const ::core::ffi::c_char) as ::core::ffi::c_int
            != (afterLast == NULL as *const ::core::ffi::c_char) as ::core::ffi::c_int
    {
        return URI_ERROR_NULL;
    }
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = defaultMemoryManager.as_ptr();
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    if php_zend_type_core::ptr_is_present(first.is_null())
        && uriIsWellFormedPathA(first, afterLast, uriHasHostA(uri)) == URI_FALSE
    {
        return URI_ERROR_SYNTAX;
    }
    let mut res: ::core::ffi::c_int = uriFreeUriPathA(uri, memory);
    if res != URI_SUCCESS {
        return res;
    }
    php_zend_helpers::ptr_mut(uri).absolutePath = URI_FALSE as UriBool;
    if php_zend_type_core::ptr_is_absent(first.is_null()) {
        return URI_SUCCESS;
    }
    if php_zend_helpers::ptr_mut(uri).owner == URI_FALSE {
        res = uriMakeOwnerMmA(uri, memory);
        if res != URI_SUCCESS {
            return res;
        }
    }
    res = uriInternalSetPathA(uri, first, afterLast, memory);
    return res;
    }







pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
