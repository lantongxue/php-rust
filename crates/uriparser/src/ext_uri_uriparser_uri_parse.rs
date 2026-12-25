extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn uriParseIpFourAddressA(
        octetOutput: *mut ::core::ffi::c_uchar,
        first: *const ::core::ffi::c_char,
        afterLast: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn uriParseIpFourAddressW(
        octetOutput: *mut ::core::ffi::c_uchar,
        first: *const wchar_t,
        afterLast: *const wchar_t,
    ) -> ::core::ffi::c_int;
    static uriSafeToPointToA: *const ::core::ffi::c_char;
    fn uriResetUriA(uri: *mut UriUriA);
    fn uriFreeUriPathA(
        uri: *mut UriUriA,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriFixEmptyTrailSegmentA(uri: *mut UriUriA, memory: *mut UriMemoryManager);
    static uriSafeToPointToW: *const wchar_t;
    fn uriResetUriW(uri: *mut UriUriW);
    fn uriFreeUriPathW(
        uri: *mut UriUriW,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriFixEmptyTrailSegmentW(uri: *mut UriUriW, memory: *mut UriMemoryManager);
    static mut defaultMemoryManager: UriMemoryManager;
    fn uriMemoryManagerIsComplete(memory: *const UriMemoryManager) -> UriBool;
    fn uriWriteQuadToDoubleByte(
        hexDigits: *const ::core::ffi::c_uchar,
        digitCount: ::core::ffi::c_int,
        output: *mut ::core::ffi::c_uchar,
    );
    fn uriGetOctetValue(
        digits: *const ::core::ffi::c_uchar,
        digitCount: ::core::ffi::c_int,
    ) -> ::core::ffi::c_uchar;
    fn wcslen(__s: *const wchar_t) -> ::core::ffi::c_ulong;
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
pub struct UriMemoryManagerStruct {
    pub malloc: UriFuncMalloc,
    pub calloc: UriFuncCalloc,
    pub realloc: UriFuncRealloc,
    pub reallocarray: UriFuncReallocarray,
    pub free: UriFuncFree,
    pub userData: *mut ::core::ffi::c_void,
}
pub type UriFuncFree = Option<
    unsafe extern "C" fn(*mut UriMemoryManagerStruct, *mut ::core::ffi::c_void) -> (),
>;
pub type UriFuncReallocarray = Option<
    unsafe extern "C" fn(
        *mut UriMemoryManagerStruct,
        *mut ::core::ffi::c_void,
        size_t,
        size_t,
    ) -> *mut ::core::ffi::c_void,
>;
pub type UriFuncRealloc = Option<
    unsafe extern "C" fn(
        *mut UriMemoryManagerStruct,
        *mut ::core::ffi::c_void,
        size_t,
    ) -> *mut ::core::ffi::c_void,
>;
pub type UriFuncCalloc = Option<
    unsafe extern "C" fn(
        *mut UriMemoryManagerStruct,
        size_t,
        size_t,
    ) -> *mut ::core::ffi::c_void,
>;
pub type UriFuncMalloc = Option<
    unsafe extern "C" fn(*mut UriMemoryManagerStruct, size_t) -> *mut ::core::ffi::c_void,
>;
pub type UriMemoryManager = UriMemoryManagerStruct;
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
pub struct UriParserStateStructA {
    pub uri: *mut UriUriA,
    pub errorCode: ::core::ffi::c_int,
    pub errorPos: *const ::core::ffi::c_char,
    pub reserved: *mut ::core::ffi::c_void,
}
pub type UriParserStateA = UriParserStateStructA;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct UriParserStateStructW {
    pub uri: *mut UriUriW,
    pub errorCode: ::core::ffi::c_int,
    pub errorPos: *const wchar_t,
    pub reserved: *mut ::core::ffi::c_void,
}
pub type UriParserStateW = UriParserStateStructW;
pub const URI_TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const URI_FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URI_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URI_ERROR_SYNTAX: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const URI_ERROR_NULL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const URI_ERROR_MALLOC: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const URI_ERROR_MEMORY_MANAGER_INCOMPLETE: ::core::ffi::c_int = 10
    as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn uriStopSyntaxA(
    mut state: *mut UriParserStateA,
    mut errorPos: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) {
    uriFreeUriMembersMmA((*state).uri, memory);
    (*state).errorPos = errorPos;
    (*state).errorCode = URI_ERROR_SYNTAX;
}
#[inline]
unsafe extern "C" fn uriStopMallocA(
    mut state: *mut UriParserStateA,
    mut memory: *mut UriMemoryManager,
) {
    uriFreeUriMembersMmA((*state).uri, memory);
    (*state).errorPos = ::core::ptr::null::<::core::ffi::c_char>();
    (*state).errorCode = URI_ERROR_MALLOC;
}
#[inline]
unsafe extern "C" fn uriParseAuthorityA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    if first >= afterLast {
        (*(*state).uri).hostText.first = uriSafeToPointToA;
        (*(*state).uri).hostText.afterLast = uriSafeToPointToA;
        return afterLast;
    }
    match *first as ::core::ffi::c_int {
        91 => {
            let afterIpLit2: *const ::core::ffi::c_char = uriParseIpLit2A(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(afterIpLit2.is_null()) {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            (*(*state).uri).hostText.first = first
                .offset(1 as ::core::ffi::c_int as isize);
            return uriParseAuthorityTwoA(state, afterIpLit2, afterLast);
        }
        65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104
        | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79
        | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86
        | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54
        | 55 | 56 | 57 | 45 | 46 | 95 | 126 | 33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44
        | 59 | 61 | 58 | 64 | 37 => {
            (*(*state).uri).userInfo.first = first;
            return uriParseOwnHostUserInfoNzA(state, first, afterLast, memory);
        }
        _ => {
            (*(*state).uri).hostText.first = uriSafeToPointToA;
            (*(*state).uri).hostText.afterLast = uriSafeToPointToA;
            return first;
        }
    };
}
#[inline]
unsafe extern "C" fn uriParseAuthorityTwoA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    if first >= afterLast {
        return afterLast;
    }
    match *first as ::core::ffi::c_int {
        58 => {
            let afterPort: *const ::core::ffi::c_char = uriParsePortA(
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(afterPort.is_null()) {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            (*(*state).uri).portText.first = first
                .offset(1 as ::core::ffi::c_int as isize);
            (*(*state).uri).portText.afterLast = afterPort;
            return afterPort;
        }
        _ => return first,
    };
}
unsafe extern "C" fn uriParseHexZeroA(
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    loop {
        if first >= afterLast {
            return afterLast;
        }
        match *first as ::core::ffi::c_int {
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98 | 99 | 100 | 101
            | 102 | 65 | 66 | 67 | 68 | 69 | 70 => {}
            _ => {
                break;
            }
        }
        first = first.offset(1 as ::core::ffi::c_int as isize);
    }
    return first;
}
#[inline]
unsafe extern "C" fn uriParseHierPartA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    if first >= afterLast {
        return afterLast;
    }
    match *first as ::core::ffi::c_int {
        65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104
        | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79
        | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86
        | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54
        | 55 | 56 | 57 | 45 | 46 | 95 | 126 | 33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44
        | 59 | 61 | 58 | 64 | 37 => {
            return uriParsePathRootlessA(state, first, afterLast, memory);
        }
        47 => {
            return uriParsePartHelperTwoA(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            );
        }
        _ => return first,
    };
}
unsafe extern "C" fn uriParseIpFutLoopA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    let originalFirst: *const ::core::ffi::c_char = first;
    while first < afterLast {
        match *first as ::core::ffi::c_int {
            58 | 33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 59 | 61 | 65 | 66 | 67 | 68
            | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104 | 72 | 105 | 73
            | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79 | 112 | 80
            | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86 | 119 | 87
            | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56
            | 57 | 45 | 46 | 95 | 126 => {}
            _ => {
                break;
            }
        }
        first = first.offset(1 as ::core::ffi::c_int as isize);
    }
    if first == originalFirst {
        uriStopSyntaxA(state, first, memory);
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    return first;
}
unsafe extern "C" fn uriParseIpFutureA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    if first >= afterLast {
        uriStopSyntaxA(state, afterLast, memory);
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if (afterLast.offset_from(first) as ::core::ffi::c_long) < 2 as ::core::ffi::c_long {
        uriStopSyntaxA(state, afterLast, memory);
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    match *first.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int {
        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98 | 99 | 100 | 101 | 102
        | 65 | 66 | 67 | 68 | 69 | 70 => {
            let mut afterIpFutLoop: *const ::core::ffi::c_char = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
            let afterHexZero: *const ::core::ffi::c_char = uriParseHexZeroA(
                first.offset(2 as ::core::ffi::c_int as isize),
                afterLast,
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(afterHexZero.is_null()) {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            if afterHexZero >= afterLast {
                uriStopSyntaxA(state, afterLast, memory);
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            if *afterHexZero as ::core::ffi::c_int != '.' as i32 {
                uriStopSyntaxA(state, afterHexZero, memory);
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            (*(*state).uri).hostText.first = first;
            (*(*state).uri).hostData.ipFuture.first = first;
            afterIpFutLoop = uriParseIpFutLoopA(
                state,
                afterHexZero.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            );
            if php_zend_type_core::ptr_is_absent(afterIpFutLoop.is_null()) {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            (*(*state).uri).hostText.afterLast = afterIpFutLoop;
            (*(*state).uri).hostData.ipFuture.afterLast = afterIpFutLoop;
            return afterIpFutLoop;
        }
        _ => {
            uriStopSyntaxA(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                memory,
            );
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
    };
}
#[inline]
unsafe extern "C" fn uriParseIpLit2A(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    if first >= afterLast {
        uriStopSyntaxA(state, afterLast, memory);
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    match *first as ::core::ffi::c_int {
        118 | 86 => {
            let afterIpFuture: *const ::core::ffi::c_char = uriParseIpFutureA(
                state,
                first,
                afterLast,
                memory,
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(afterIpFuture.is_null()) {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            if afterIpFuture >= afterLast {
                uriStopSyntaxA(state, afterLast, memory);
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            if *afterIpFuture as ::core::ffi::c_int != ']' as i32 {
                uriStopSyntaxA(state, afterIpFuture, memory);
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            return afterIpFuture.offset(1 as ::core::ffi::c_int as isize);
        }
        58 | 93 | 48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98 | 99 | 100
        | 101 | 102 | 65 | 66 | 67 | 68 | 69 | 70 => {
            (*(*state).uri).hostData.ip6 = (*memory)
                .malloc
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                (1 as size_t).wrapping_mul(::core::mem::size_of::<UriIp6>() as size_t),
            ) as *mut UriIp6;
            if (*(*state).uri).hostData.ip6.is_null() {
                uriStopMallocA(state, memory);
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            return uriParseIPv6address2A(state, first, afterLast, memory);
        }
        _ => {
            uriStopSyntaxA(state, first, memory);
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
    };
}
unsafe extern "C" fn uriParseIPv6address2A(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    let mut zipperEver: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut quadsDone: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut digitCount: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut digitHistory: [::core::ffi::c_uchar; 4] = [0; 4];
    let mut ip4OctetsDone: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut quadsAfterZipper: [::core::ffi::c_uchar; 14] = [0; 14];
    let mut quadsAfterZipperCount: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    loop {
        if first >= afterLast {
            uriStopSyntaxA(state, afterLast, memory);
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        if ip4OctetsDone > 0 as ::core::ffi::c_int {
            loop {
                match *first as ::core::ffi::c_int {
                    48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                        if digitCount == 4 as ::core::ffi::c_int {
                            uriStopSyntaxA(state, first, memory);
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        }
                        let fresh0 = digitCount;
                        digitCount = digitCount + 1;
                        digitHistory[fresh0 as usize] = (9 as ::core::ffi::c_int
                            + *first as ::core::ffi::c_int - '9' as i32)
                            as ::core::ffi::c_uchar;
                    }
                    46 => {
                        if ip4OctetsDone == 4 as ::core::ffi::c_int
                            || digitCount == 0 as ::core::ffi::c_int
                            || digitCount == 4 as ::core::ffi::c_int
                        {
                            uriStopSyntaxA(state, first, memory);
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        } else if digitCount > 1 as ::core::ffi::c_int
                            && digitHistory[0 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                        {
                            uriStopSyntaxA(
                                state,
                                first.offset(-(digitCount as isize)),
                                memory,
                            );
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        } else if digitCount == 3 as ::core::ffi::c_int
                            && 100 as ::core::ffi::c_int
                                * digitHistory[0 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_int
                                + 10 as ::core::ffi::c_int
                                    * digitHistory[1 as ::core::ffi::c_int as usize]
                                        as ::core::ffi::c_int
                                + digitHistory[2 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_int > 255 as ::core::ffi::c_int
                        {
                            if digitHistory[0 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int > 2 as ::core::ffi::c_int
                            {
                                uriStopSyntaxA(
                                    state,
                                    first.offset(-(3 as ::core::ffi::c_int as isize)),
                                    memory,
                                );
                            } else if digitHistory[1 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int > 5 as ::core::ffi::c_int
                            {
                                uriStopSyntaxA(
                                    state,
                                    first.offset(-(2 as ::core::ffi::c_int as isize)),
                                    memory,
                                );
                            } else {
                                uriStopSyntaxA(
                                    state,
                                    first.offset(-(1 as ::core::ffi::c_int as isize)),
                                    memory,
                                );
                            }
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        }
                        (*(*(*state).uri).hostData.ip6)
                            .data[(16 as ::core::ffi::c_int - 4 as ::core::ffi::c_int
                            + ip4OctetsDone) as usize] = uriGetOctetValue(
                            &raw mut digitHistory as *mut ::core::ffi::c_uchar,
                            digitCount,
                        );
                        digitCount = 0 as ::core::ffi::c_int;
                        ip4OctetsDone += 1;
                    }
                    93 => {
                        if ip4OctetsDone != 3 as ::core::ffi::c_int
                            || digitCount == 0 as ::core::ffi::c_int
                            || digitCount == 4 as ::core::ffi::c_int
                        {
                            uriStopSyntaxA(state, first, memory);
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        } else if digitCount > 1 as ::core::ffi::c_int
                            && digitHistory[0 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                        {
                            uriStopSyntaxA(
                                state,
                                first.offset(-(digitCount as isize)),
                                memory,
                            );
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        } else if digitCount == 3 as ::core::ffi::c_int
                            && 100 as ::core::ffi::c_int
                                * digitHistory[0 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_int
                                + 10 as ::core::ffi::c_int
                                    * digitHistory[1 as ::core::ffi::c_int as usize]
                                        as ::core::ffi::c_int
                                + digitHistory[2 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_int > 255 as ::core::ffi::c_int
                        {
                            if digitHistory[0 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int > 2 as ::core::ffi::c_int
                            {
                                uriStopSyntaxA(
                                    state,
                                    first.offset(-(3 as ::core::ffi::c_int as isize)),
                                    memory,
                                );
                            } else if digitHistory[1 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int > 5 as ::core::ffi::c_int
                            {
                                uriStopSyntaxA(
                                    state,
                                    first.offset(-(2 as ::core::ffi::c_int as isize)),
                                    memory,
                                );
                            } else {
                                uriStopSyntaxA(
                                    state,
                                    first.offset(-(1 as ::core::ffi::c_int as isize)),
                                    memory,
                                );
                            }
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        }
                        (*(*state).uri).hostText.afterLast = first;
                        memcpy(
                            (&raw mut (*(*(*state).uri).hostData.ip6).data
                                as *mut ::core::ffi::c_uchar)
                                .offset(16 as ::core::ffi::c_int as isize)
                                .offset(-(4 as ::core::ffi::c_int as isize))
                                .offset(
                                    -((2 as ::core::ffi::c_int * quadsAfterZipperCount)
                                        as isize),
                                ) as *mut ::core::ffi::c_void,
                            &raw mut quadsAfterZipper as *mut ::core::ffi::c_uchar
                                as *const ::core::ffi::c_void,
                            (2 as ::core::ffi::c_int * quadsAfterZipperCount) as size_t,
                        );
                        (*(*(*state).uri).hostData.ip6)
                            .data[(16 as ::core::ffi::c_int - 4 as ::core::ffi::c_int
                            + 3 as ::core::ffi::c_int) as usize] = uriGetOctetValue(
                            &raw mut digitHistory as *mut ::core::ffi::c_uchar,
                            digitCount,
                        );
                        return first.offset(1 as ::core::ffi::c_int as isize);
                    }
                    _ => {
                        uriStopSyntaxA(state, first, memory);
                        return ::core::ptr::null::<::core::ffi::c_char>();
                    }
                }
                first = first.offset(1);
                if first >= afterLast {
                    uriStopSyntaxA(state, afterLast, memory);
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
            }
        } else {
            let mut letterAmong: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut walking: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
            loop {
                match *first as ::core::ffi::c_int {
                    97 | 98 | 99 | 100 | 101 | 102 => {
                        letterAmong = 1 as ::core::ffi::c_int;
                        if digitCount == 4 as ::core::ffi::c_int {
                            uriStopSyntaxA(state, first, memory);
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        }
                        digitHistory[digitCount as usize] = (15 as ::core::ffi::c_int
                            + *first as ::core::ffi::c_int - 'f' as i32)
                            as ::core::ffi::c_uchar;
                        digitCount += 1;
                    }
                    65 | 66 | 67 | 68 | 69 | 70 => {
                        letterAmong = 1 as ::core::ffi::c_int;
                        if digitCount == 4 as ::core::ffi::c_int {
                            uriStopSyntaxA(state, first, memory);
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        }
                        digitHistory[digitCount as usize] = (15 as ::core::ffi::c_int
                            + *first as ::core::ffi::c_int - 'F' as i32)
                            as ::core::ffi::c_uchar;
                        digitCount += 1;
                    }
                    48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                        if digitCount == 4 as ::core::ffi::c_int {
                            uriStopSyntaxA(state, first, memory);
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        }
                        digitHistory[digitCount as usize] = (9 as ::core::ffi::c_int
                            + *first as ::core::ffi::c_int - '9' as i32)
                            as ::core::ffi::c_uchar;
                        digitCount += 1;
                    }
                    58 => {
                        let mut setZipper: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                        if digitCount > 0 as ::core::ffi::c_int {
                            if php_zend_type_core::value_is_nonzero(zipperEver) {
                                uriWriteQuadToDoubleByte(
                                    &raw mut digitHistory as *mut ::core::ffi::c_uchar,
                                    digitCount,
                                    (&raw mut quadsAfterZipper as *mut ::core::ffi::c_uchar)
                                        .offset(
                                            (2 as ::core::ffi::c_int * quadsAfterZipperCount) as isize,
                                        ),
                                );
                                quadsAfterZipperCount += 1;
                            } else {
                                uriWriteQuadToDoubleByte(
                                    &raw mut digitHistory as *mut ::core::ffi::c_uchar,
                                    digitCount,
                                    (&raw mut (*(*(*state).uri).hostData.ip6).data
                                        as *mut ::core::ffi::c_uchar)
                                        .offset((2 as ::core::ffi::c_int * quadsDone) as isize),
                                );
                            }
                            quadsDone += 1;
                            digitCount = 0 as ::core::ffi::c_int;
                        }
                        letterAmong = 0 as ::core::ffi::c_int;
                        if quadsDone >= 8 as ::core::ffi::c_int - zipperEver {
                            uriStopSyntaxA(state, first, memory);
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        }
                        if (afterLast.offset_from(first) as ::core::ffi::c_long)
                            < 2 as ::core::ffi::c_long
                        {
                            uriStopSyntaxA(state, afterLast, memory);
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        }
                        if *first.offset(1 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int == ':' as i32
                        {
                            let resetOffset: ::core::ffi::c_int = 2 as ::core::ffi::c_int
                                * (quadsDone
                                    + (digitCount > 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int);
                            first = first.offset(1);
                            if php_zend_type_core::value_is_nonzero(zipperEver) {
                                uriStopSyntaxA(state, first, memory);
                                return ::core::ptr::null::<::core::ffi::c_char>();
                            }
                            memset(
                                (&raw mut (*(*(*state).uri).hostData.ip6).data
                                    as *mut ::core::ffi::c_uchar)
                                    .offset(resetOffset as isize) as *mut ::core::ffi::c_void,
                                0 as ::core::ffi::c_int,
                                (16 as ::core::ffi::c_int - resetOffset) as size_t,
                            );
                            setZipper = 1 as ::core::ffi::c_int;
                            if (afterLast.offset_from(first) as ::core::ffi::c_long)
                                < 2 as ::core::ffi::c_long
                            {
                                uriStopSyntaxA(state, afterLast, memory);
                                return ::core::ptr::null::<::core::ffi::c_char>();
                            }
                            if *first.offset(1 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int == ':' as i32
                            {
                                uriStopSyntaxA(
                                    state,
                                    first.offset(1 as ::core::ffi::c_int as isize),
                                    memory,
                                );
                                return ::core::ptr::null::<::core::ffi::c_char>();
                            }
                        } else if quadsDone == 0 as ::core::ffi::c_int
                            || *first.offset(1 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int == ']' as i32
                        {
                            uriStopSyntaxA(state, first, memory);
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        }
                        if php_zend_type_core::value_is_nonzero(setZipper) {
                            zipperEver = 1 as ::core::ffi::c_int;
                        }
                    }
                    46 => {
                        if quadsDone + zipperEver > 6 as ::core::ffi::c_int
                            || php_zend_type_core::value_is_zero(zipperEver) && quadsDone < 6 as ::core::ffi::c_int
                            || php_zend_type_core::value_is_nonzero(letterAmong) || digitCount == 0 as ::core::ffi::c_int
                            || digitCount == 4 as ::core::ffi::c_int
                        {
                            uriStopSyntaxA(state, first, memory);
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        } else if digitCount > 1 as ::core::ffi::c_int
                            && digitHistory[0 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                        {
                            uriStopSyntaxA(
                                state,
                                first.offset(-(digitCount as isize)),
                                memory,
                            );
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        } else if digitCount == 3 as ::core::ffi::c_int
                            && 100 as ::core::ffi::c_int
                                * digitHistory[0 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_int
                                + 10 as ::core::ffi::c_int
                                    * digitHistory[1 as ::core::ffi::c_int as usize]
                                        as ::core::ffi::c_int
                                + digitHistory[2 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_int > 255 as ::core::ffi::c_int
                        {
                            if digitHistory[0 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int > 2 as ::core::ffi::c_int
                            {
                                uriStopSyntaxA(
                                    state,
                                    first.offset(-(3 as ::core::ffi::c_int as isize)),
                                    memory,
                                );
                            } else if digitHistory[1 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int > 5 as ::core::ffi::c_int
                            {
                                uriStopSyntaxA(
                                    state,
                                    first.offset(-(2 as ::core::ffi::c_int as isize)),
                                    memory,
                                );
                            } else {
                                uriStopSyntaxA(
                                    state,
                                    first.offset(-(1 as ::core::ffi::c_int as isize)),
                                    memory,
                                );
                            }
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        }
                        (*(*(*state).uri).hostData.ip6)
                            .data[(16 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                            as usize] = uriGetOctetValue(
                            &raw mut digitHistory as *mut ::core::ffi::c_uchar,
                            digitCount,
                        );
                        digitCount = 0 as ::core::ffi::c_int;
                        ip4OctetsDone = 1 as ::core::ffi::c_int;
                        walking = 0 as ::core::ffi::c_int;
                    }
                    93 => {
                        if php_zend_type_core::value_is_zero(zipperEver)
                            && !(quadsDone == 7 as ::core::ffi::c_int
                                && digitCount > 0 as ::core::ffi::c_int)
                        {
                            uriStopSyntaxA(state, first, memory);
                            return ::core::ptr::null::<::core::ffi::c_char>();
                        }
                        if digitCount > 0 as ::core::ffi::c_int {
                            if php_zend_type_core::value_is_nonzero(zipperEver) {
                                if quadsDone >= 7 as ::core::ffi::c_int {
                                    uriStopSyntaxA(state, first, memory);
                                    return ::core::ptr::null::<::core::ffi::c_char>();
                                }
                                uriWriteQuadToDoubleByte(
                                    &raw mut digitHistory as *mut ::core::ffi::c_uchar,
                                    digitCount,
                                    (&raw mut quadsAfterZipper as *mut ::core::ffi::c_uchar)
                                        .offset(
                                            (2 as ::core::ffi::c_int * quadsAfterZipperCount) as isize,
                                        ),
                                );
                                quadsAfterZipperCount += 1;
                            } else {
                                uriWriteQuadToDoubleByte(
                                    &raw mut digitHistory as *mut ::core::ffi::c_uchar,
                                    digitCount,
                                    (&raw mut (*(*(*state).uri).hostData.ip6).data
                                        as *mut ::core::ffi::c_uchar)
                                        .offset((2 as ::core::ffi::c_int * quadsDone) as isize),
                                );
                            }
                        }
                        memcpy(
                            (&raw mut (*(*(*state).uri).hostData.ip6).data
                                as *mut ::core::ffi::c_uchar)
                                .offset(16 as ::core::ffi::c_int as isize)
                                .offset(
                                    -((2 as ::core::ffi::c_int * quadsAfterZipperCount)
                                        as isize),
                                ) as *mut ::core::ffi::c_void,
                            &raw mut quadsAfterZipper as *mut ::core::ffi::c_uchar
                                as *const ::core::ffi::c_void,
                            (2 as ::core::ffi::c_int * quadsAfterZipperCount) as size_t,
                        );
                        (*(*state).uri).hostText.afterLast = first;
                        return first.offset(1 as ::core::ffi::c_int as isize);
                    }
                    _ => {
                        uriStopSyntaxA(state, first, memory);
                        return ::core::ptr::null::<::core::ffi::c_char>();
                    }
                }
                first = first.offset(1);
                if first >= afterLast {
                    uriStopSyntaxA(state, afterLast, memory);
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                if !(php_zend_type_core::value_is_nonzero(walking)) {
                    break;
                }
            }
        }
    };
}
unsafe extern "C" fn uriParseMustBeSegmentNzNcA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    loop {
        if first >= afterLast {
            if uriPushPathSegmentA(state, (*(*state).uri).scheme.first, first, memory)
                == 0
            {
                uriStopMallocA(state, memory);
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            (*(*state).uri).scheme.first = ::core::ptr::null::<::core::ffi::c_char>();
            return afterLast;
        }
        match *first as ::core::ffi::c_int {
            37 => {
                let afterPctEncoded: *const ::core::ffi::c_char = uriParsePctEncodedA(
                    state,
                    first,
                    afterLast,
                    memory,
                ) as *const ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_absent(afterPctEncoded.is_null()) {
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                first = afterPctEncoded;
            }
            64 | 33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 59 | 61 | 65 | 66 | 67 | 68
            | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104 | 72 | 105 | 73
            | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79 | 112 | 80
            | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86 | 119 | 87
            | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56
            | 57 | 45 | 46 | 95 | 126 => {
                first = first.offset(1 as ::core::ffi::c_int as isize);
            }
            47 => {
                let mut afterZeroMoreSlashSegs: *const ::core::ffi::c_char = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                let mut afterSegment: *const ::core::ffi::c_char = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                if uriPushPathSegmentA(
                    state,
                    (*(*state).uri).scheme.first,
                    first,
                    memory,
                ) == 0
                {
                    uriStopMallocA(state, memory);
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                (*(*state).uri).scheme.first = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                afterSegment = uriParseSegmentA(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterLast,
                    memory,
                );
                if php_zend_type_core::ptr_is_absent(afterSegment.is_null()) {
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                if uriPushPathSegmentA(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterSegment,
                    memory,
                ) == 0
                {
                    uriStopMallocA(state, memory);
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                afterZeroMoreSlashSegs = uriParseZeroMoreSlashSegsA(
                    state,
                    afterSegment,
                    afterLast,
                    memory,
                );
                if php_zend_type_core::ptr_is_absent(afterZeroMoreSlashSegs.is_null()) {
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                return uriParseUriTailA(
                    state,
                    afterZeroMoreSlashSegs,
                    afterLast,
                    memory,
                );
            }
            _ => {
                if uriPushPathSegmentA(
                    state,
                    (*(*state).uri).scheme.first,
                    first,
                    memory,
                ) == 0
                {
                    uriStopMallocA(state, memory);
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                (*(*state).uri).scheme.first = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                return uriParseUriTailA(state, first, afterLast, memory);
            }
        }
    };
}
#[inline]
unsafe extern "C" fn uriParseOwnHostA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    if first >= afterLast {
        (*(*state).uri).hostText.afterLast = afterLast;
        return afterLast;
    }
    match *first as ::core::ffi::c_int {
        91 => {
            let afterIpLit2: *const ::core::ffi::c_char = uriParseIpLit2A(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(afterIpLit2.is_null()) {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            (*(*state).uri).hostText.first = first
                .offset(1 as ::core::ffi::c_int as isize);
            return uriParseAuthorityTwoA(state, afterIpLit2, afterLast);
        }
        _ => return uriParseOwnHost2A(state, first, afterLast, memory),
    };
}
#[inline]
unsafe extern "C" fn uriOnExitOwnHost2A(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    (*(*state).uri).hostText.afterLast = first;
    (*(*state).uri).hostData.ip4 = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        (1 as size_t).wrapping_mul(::core::mem::size_of::<UriIp4>() as size_t),
    ) as *mut UriIp4;
    if (*(*state).uri).hostData.ip4.is_null() {
        return URI_FALSE;
    }
    if uriParseIpFourAddressA(
        &raw mut (*(*(*state).uri).hostData.ip4).data as *mut ::core::ffi::c_uchar,
        (*(*state).uri).hostText.first,
        (*(*state).uri).hostText.afterLast,
    ) != 0
    {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*(*state).uri).hostData.ip4 as *mut ::core::ffi::c_void,
        );
        (*(*state).uri).hostData.ip4 = ::core::ptr::null_mut::<UriIp4>();
    }
    return URI_TRUE;
}
unsafe extern "C" fn uriParseOwnHost2A(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    loop {
        if first >= afterLast {
            if uriOnExitOwnHost2A(state, first, memory) == 0 {
                uriStopMallocA(state, memory);
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            return afterLast;
        }
        match *first as ::core::ffi::c_int {
            37 | 33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 59 | 61 | 65 | 66 | 67 | 68
            | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104 | 72 | 105 | 73
            | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79 | 112 | 80
            | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86 | 119 | 87
            | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56
            | 57 | 45 | 46 | 95 | 126 => {}
            _ => {
                break;
            }
        }
        let afterPctSubUnres: *const ::core::ffi::c_char = uriParsePctSubUnresA(
            state,
            first,
            afterLast,
            memory,
        ) as *const ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(afterPctSubUnres.is_null()) {
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        first = afterPctSubUnres;
    }
    if uriOnExitOwnHost2A(state, first, memory) == 0 {
        uriStopMallocA(state, memory);
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    return uriParseAuthorityTwoA(state, first, afterLast);
}
#[inline]
unsafe extern "C" fn uriOnExitOwnHostUserInfoA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    (*(*state).uri).hostText.first = (*(*state).uri).userInfo.first;
    (*(*state).uri).userInfo.first = ::core::ptr::null::<::core::ffi::c_char>();
    (*(*state).uri).hostText.afterLast = first;
    (*(*state).uri).hostData.ip4 = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        (1 as size_t).wrapping_mul(::core::mem::size_of::<UriIp4>() as size_t),
    ) as *mut UriIp4;
    if (*(*state).uri).hostData.ip4.is_null() {
        return URI_FALSE;
    }
    if uriParseIpFourAddressA(
        &raw mut (*(*(*state).uri).hostData.ip4).data as *mut ::core::ffi::c_uchar,
        (*(*state).uri).hostText.first,
        (*(*state).uri).hostText.afterLast,
    ) != 0
    {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*(*state).uri).hostData.ip4 as *mut ::core::ffi::c_void,
        );
        (*(*state).uri).hostData.ip4 = ::core::ptr::null_mut::<UriIp4>();
    }
    return URI_TRUE;
}
unsafe extern "C" fn uriParseOwnHostUserInfoNzA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    let originalFirst: *const ::core::ffi::c_char = first;
    while first < afterLast {
        match *first as ::core::ffi::c_int {
            37 | 33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 59 | 61 | 65 | 66 | 67 | 68
            | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104 | 72 | 105 | 73
            | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79 | 112 | 80
            | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86 | 119 | 87
            | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56
            | 57 | 45 | 46 | 95 | 126 => {}
            _ => {
                break;
            }
        }
        let afterPctSubUnres: *const ::core::ffi::c_char = uriParsePctSubUnresA(
            state,
            first,
            afterLast,
            memory,
        ) as *const ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(afterPctSubUnres.is_null()) {
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        first = afterPctSubUnres;
    }
    if first < afterLast {
        match *first as ::core::ffi::c_int {
            58 => {
                (*(*state).uri).hostText.afterLast = first;
                (*(*state).uri).portText.first = first
                    .offset(1 as ::core::ffi::c_int as isize);
                return uriParseOwnPortUserInfoA(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterLast,
                    memory,
                );
            }
            64 => {
                (*(*state).uri).userInfo.afterLast = first;
                (*(*state).uri).hostText.first = first
                    .offset(1 as ::core::ffi::c_int as isize);
                return uriParseOwnHostA(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterLast,
                    memory,
                );
            }
            _ => {}
        }
    }
    if first == originalFirst {
        uriStopSyntaxA(state, afterLast, memory);
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if uriOnExitOwnHostUserInfoA(state, first, memory) == 0 {
        uriStopMallocA(state, memory);
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    return first;
}
#[inline]
unsafe extern "C" fn uriOnExitOwnPortUserInfoA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    (*(*state).uri).hostText.first = (*(*state).uri).userInfo.first;
    (*(*state).uri).userInfo.first = ::core::ptr::null::<::core::ffi::c_char>();
    (*(*state).uri).portText.afterLast = first;
    (*(*state).uri).hostData.ip4 = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        (1 as size_t).wrapping_mul(::core::mem::size_of::<UriIp4>() as size_t),
    ) as *mut UriIp4;
    if (*(*state).uri).hostData.ip4.is_null() {
        return URI_FALSE;
    }
    if uriParseIpFourAddressA(
        &raw mut (*(*(*state).uri).hostData.ip4).data as *mut ::core::ffi::c_uchar,
        (*(*state).uri).hostText.first,
        (*(*state).uri).hostText.afterLast,
    ) != 0
    {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*(*state).uri).hostData.ip4 as *mut ::core::ffi::c_void,
        );
        (*(*state).uri).hostData.ip4 = ::core::ptr::null_mut::<UriIp4>();
    }
    return URI_TRUE;
}
unsafe extern "C" fn uriParseOwnPortUserInfoA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    let mut afterPct: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    loop {
        if first >= afterLast {
            if uriOnExitOwnPortUserInfoA(state, first, memory) == 0 {
                uriStopMallocA(state, memory);
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            return afterLast;
        }
        match *first as ::core::ffi::c_int {
            33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 59 | 61 | 45 | 46 | 95 | 126
            | 58 | 65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103
            | 71 | 104 | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110
            | 78 | 111 | 79 | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117
            | 85 | 118 | 86 | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 => {
                (*(*state).uri).hostText.afterLast = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                (*(*state).uri).portText.first = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                return uriParseOwnUserInfoA(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterLast,
                    memory,
                );
            }
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                first = first.offset(1 as ::core::ffi::c_int as isize);
            }
            37 => {
                (*(*state).uri).portText.first = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                afterPct = uriParsePctEncodedA(state, first, afterLast, memory)
                    as *const ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_absent(afterPct.is_null()) {
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                return uriParseOwnUserInfoA(state, afterPct, afterLast, memory);
            }
            64 => {
                (*(*state).uri).hostText.afterLast = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                (*(*state).uri).portText.first = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                (*(*state).uri).userInfo.afterLast = first;
                (*(*state).uri).hostText.first = first
                    .offset(1 as ::core::ffi::c_int as isize);
                return uriParseOwnHostA(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterLast,
                    memory,
                );
            }
            _ => {
                if uriOnExitOwnPortUserInfoA(state, first, memory) == 0 {
                    uriStopMallocA(state, memory);
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                return first;
            }
        }
    };
}
unsafe extern "C" fn uriParseOwnUserInfoA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    loop {
        if first >= afterLast {
            uriStopSyntaxA(state, afterLast, memory);
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        match *first as ::core::ffi::c_int {
            37 | 33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 59 | 61 | 65 | 66 | 67 | 68
            | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104 | 72 | 105 | 73
            | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79 | 112 | 80
            | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86 | 119 | 87
            | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56
            | 57 | 45 | 46 | 95 | 126 => {
                let afterPctSubUnres: *const ::core::ffi::c_char = uriParsePctSubUnresA(
                    state,
                    first,
                    afterLast,
                    memory,
                ) as *const ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_absent(afterPctSubUnres.is_null()) {
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                first = afterPctSubUnres;
            }
            58 => {
                first = first.offset(1 as ::core::ffi::c_int as isize);
            }
            64 => {
                (*(*state).uri).userInfo.afterLast = first;
                (*(*state).uri).hostText.first = first
                    .offset(1 as ::core::ffi::c_int as isize);
                return uriParseOwnHostA(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterLast,
                    memory,
                );
            }
            _ => {
                uriStopSyntaxA(state, first, memory);
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
        }
    };
}
#[inline]
unsafe extern "C" fn uriOnExitPartHelperTwoA(mut state: *mut UriParserStateA) {
    (*(*state).uri).absolutePath = URI_TRUE as UriBool;
}
#[inline]
unsafe extern "C" fn uriParsePartHelperTwoA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    if first >= afterLast {
        uriOnExitPartHelperTwoA(state);
        return afterLast;
    }
    match *first as ::core::ffi::c_int {
        47 => {
            let afterAuthority: *const ::core::ffi::c_char = uriParseAuthorityA(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            ) as *const ::core::ffi::c_char;
            let mut afterPathAbsEmpty: *const ::core::ffi::c_char = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
            if php_zend_type_core::ptr_is_absent(afterAuthority.is_null()) {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            afterPathAbsEmpty = uriParsePathAbsEmptyA(
                state,
                afterAuthority,
                afterLast,
                memory,
            );
            uriFixEmptyTrailSegmentA((*state).uri, memory);
            return afterPathAbsEmpty;
        }
        _ => {
            uriOnExitPartHelperTwoA(state);
            return uriParsePathAbsNoLeadSlashA(state, first, afterLast, memory);
        }
    };
}
unsafe extern "C" fn uriParsePathAbsEmptyA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    loop {
        if first >= afterLast {
            return afterLast;
        }
        match *first as ::core::ffi::c_int {
            47 => {}
            _ => {
                break;
            }
        }
        let afterSegment: *const ::core::ffi::c_char = uriParseSegmentA(
            state,
            first.offset(1 as ::core::ffi::c_int as isize),
            afterLast,
            memory,
        ) as *const ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(afterSegment.is_null()) {
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        if uriPushPathSegmentA(
            state,
            first.offset(1 as ::core::ffi::c_int as isize),
            afterSegment,
            memory,
        ) == 0
        {
            uriStopMallocA(state, memory);
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        first = afterSegment;
    }
    return first;
}
#[inline]
unsafe extern "C" fn uriParsePathAbsNoLeadSlashA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    if first >= afterLast {
        return afterLast;
    }
    match *first as ::core::ffi::c_int {
        65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104
        | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79
        | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86
        | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54
        | 55 | 56 | 57 | 45 | 46 | 95 | 126 | 33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44
        | 59 | 61 | 58 | 64 | 37 => {
            let afterSegmentNz: *const ::core::ffi::c_char = uriParseSegmentNzA(
                state,
                first,
                afterLast,
                memory,
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(afterSegmentNz.is_null()) {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            if uriPushPathSegmentA(state, first, afterSegmentNz, memory) == 0 {
                uriStopMallocA(state, memory);
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            return uriParseZeroMoreSlashSegsA(state, afterSegmentNz, afterLast, memory);
        }
        _ => return first,
    };
}
#[inline]
unsafe extern "C" fn uriParsePathRootlessA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    let afterSegmentNz: *const ::core::ffi::c_char = uriParseSegmentNzA(
        state,
        first,
        afterLast,
        memory,
    ) as *const ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(afterSegmentNz.is_null()) {
        return ::core::ptr::null::<::core::ffi::c_char>()
    } else if uriPushPathSegmentA(state, first, afterSegmentNz, memory) == 0 {
        uriStopMallocA(state, memory);
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    return uriParseZeroMoreSlashSegsA(state, afterSegmentNz, afterLast, memory);
}
unsafe extern "C" fn uriParsePcharA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    if first >= afterLast {
        uriStopSyntaxA(state, afterLast, memory);
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    match *first as ::core::ffi::c_int {
        37 => return uriParsePctEncodedA(state, first, afterLast, memory),
        65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104
        | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79
        | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86
        | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54
        | 55 | 56 | 57 | 45 | 46 | 95 | 126 | 33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44
        | 59 | 61 | 58 | 64 => return first.offset(1 as ::core::ffi::c_int as isize),
        _ => {
            uriStopSyntaxA(state, first, memory);
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
    };
}
unsafe extern "C" fn uriParsePctEncodedA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    if first >= afterLast {
        uriStopSyntaxA(state, afterLast, memory);
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if (afterLast.offset_from(first) as ::core::ffi::c_long) < 2 as ::core::ffi::c_long {
        uriStopSyntaxA(state, afterLast, memory);
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    match *first.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int {
        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98 | 99 | 100 | 101 | 102
        | 65 | 66 | 67 | 68 | 69 | 70 => {
            if (afterLast.offset_from(first) as ::core::ffi::c_long)
                < 3 as ::core::ffi::c_long
            {
                uriStopSyntaxA(state, afterLast, memory);
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            match *first.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int {
                48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98 | 99 | 100
                | 101 | 102 | 65 | 66 | 67 | 68 | 69 | 70 => {
                    return first.offset(3 as ::core::ffi::c_int as isize);
                }
                _ => {
                    uriStopSyntaxA(
                        state,
                        first.offset(2 as ::core::ffi::c_int as isize),
                        memory,
                    );
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
            }
        }
        _ => {
            uriStopSyntaxA(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                memory,
            );
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
    };
}
unsafe extern "C" fn uriParsePctSubUnresA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    if first >= afterLast {
        uriStopSyntaxA(state, afterLast, memory);
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    match *first as ::core::ffi::c_int {
        37 => return uriParsePctEncodedA(state, first, afterLast, memory),
        33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 59 | 61 | 65 | 66 | 67 | 68 | 69
        | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104 | 72 | 105 | 73 | 106 | 74
        | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79 | 112 | 80 | 113 | 81
        | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86 | 119 | 87 | 120 | 88
        | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 45 | 46
        | 95 | 126 => return first.offset(1 as ::core::ffi::c_int as isize),
        _ => {
            uriStopSyntaxA(state, first, memory);
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
    };
}
unsafe extern "C" fn uriParsePortA(
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    loop {
        if first >= afterLast {
            return afterLast;
        }
        match *first as ::core::ffi::c_int {
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {}
            _ => {
                break;
            }
        }
        first = first.offset(1 as ::core::ffi::c_int as isize);
    }
    return first;
}
unsafe extern "C" fn uriParseQueryFragA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    loop {
        if first >= afterLast {
            return afterLast;
        }
        match *first as ::core::ffi::c_int {
            65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104
            | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111
            | 79 | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118
            | 86 | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52
            | 53 | 54 | 55 | 56 | 57 | 45 | 46 | 95 | 126 | 33 | 36 | 38 | 39 | 40 | 41
            | 42 | 43 | 44 | 59 | 61 | 58 | 64 | 37 => {
                let afterPchar: *const ::core::ffi::c_char = uriParsePcharA(
                    state,
                    first,
                    afterLast,
                    memory,
                ) as *const ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_absent(afterPchar.is_null()) {
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                first = afterPchar;
            }
            47 | 63 => {
                first = first.offset(1 as ::core::ffi::c_int as isize);
            }
            _ => {
                break;
            }
        }
    }
    return first;
}
unsafe extern "C" fn uriParseSegmentA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    loop {
        if first >= afterLast {
            return afterLast;
        }
        match *first as ::core::ffi::c_int {
            65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104
            | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111
            | 79 | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118
            | 86 | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52
            | 53 | 54 | 55 | 56 | 57 | 45 | 46 | 95 | 126 | 33 | 36 | 38 | 39 | 40 | 41
            | 42 | 43 | 44 | 59 | 61 | 58 | 64 | 37 => {}
            _ => {
                break;
            }
        }
        let afterPchar: *const ::core::ffi::c_char = uriParsePcharA(
            state,
            first,
            afterLast,
            memory,
        ) as *const ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(afterPchar.is_null()) {
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        first = afterPchar;
    }
    return first;
}
#[inline]
unsafe extern "C" fn uriParseSegmentNzA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    let afterPchar: *const ::core::ffi::c_char = uriParsePcharA(
        state,
        first,
        afterLast,
        memory,
    ) as *const ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(afterPchar.is_null()) {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    return uriParseSegmentA(state, afterPchar, afterLast, memory);
}
#[inline]
unsafe extern "C" fn uriOnExitSegmentNzNcOrScheme2A(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    if uriPushPathSegmentA(state, (*(*state).uri).scheme.first, first, memory) == 0 {
        return URI_FALSE;
    }
    (*(*state).uri).scheme.first = ::core::ptr::null::<::core::ffi::c_char>();
    return URI_TRUE;
}
unsafe extern "C" fn uriParseSegmentNzNcOrScheme2A(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    loop {
        if first >= afterLast {
            if uriOnExitSegmentNzNcOrScheme2A(state, first, memory) == 0 {
                uriStopMallocA(state, memory);
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            return afterLast;
        }
        match *first as ::core::ffi::c_int {
            46 | 43 | 45 | 65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102
            | 103 | 71 | 104 | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77
            | 110 | 78 | 111 | 79 | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84
            | 117 | 85 | 118 | 86 | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49
            | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                first = first.offset(1 as ::core::ffi::c_int as isize);
            }
            37 => {
                let afterPctEncoded: *const ::core::ffi::c_char = uriParsePctEncodedA(
                    state,
                    first,
                    afterLast,
                    memory,
                ) as *const ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_absent(afterPctEncoded.is_null()) {
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                return uriParseMustBeSegmentNzNcA(
                    state,
                    afterPctEncoded,
                    afterLast,
                    memory,
                );
            }
            33 | 36 | 38 | 40 | 41 | 42 | 44 | 59 | 64 | 95 | 126 | 61 | 39 => {
                return uriParseMustBeSegmentNzNcA(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterLast,
                    memory,
                );
            }
            47 => {
                let mut afterZeroMoreSlashSegs: *const ::core::ffi::c_char = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                let afterSegment: *const ::core::ffi::c_char = uriParseSegmentA(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterLast,
                    memory,
                ) as *const ::core::ffi::c_char;
                if php_zend_type_core::ptr_is_absent(afterSegment.is_null()) {
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                if uriPushPathSegmentA(
                    state,
                    (*(*state).uri).scheme.first,
                    first,
                    memory,
                ) == 0
                {
                    uriStopMallocA(state, memory);
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                (*(*state).uri).scheme.first = ::core::ptr::null::<
                    ::core::ffi::c_char,
                >();
                if uriPushPathSegmentA(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterSegment,
                    memory,
                ) == 0
                {
                    uriStopMallocA(state, memory);
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                afterZeroMoreSlashSegs = uriParseZeroMoreSlashSegsA(
                    state,
                    afterSegment,
                    afterLast,
                    memory,
                );
                if php_zend_type_core::ptr_is_absent(afterZeroMoreSlashSegs.is_null()) {
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                return uriParseUriTailA(
                    state,
                    afterZeroMoreSlashSegs,
                    afterLast,
                    memory,
                );
            }
            58 => {
                let afterHierPart: *const ::core::ffi::c_char = uriParseHierPartA(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterLast,
                    memory,
                ) as *const ::core::ffi::c_char;
                (*(*state).uri).scheme.afterLast = first;
                if php_zend_type_core::ptr_is_absent(afterHierPart.is_null()) {
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                return uriParseUriTailA(state, afterHierPart, afterLast, memory);
            }
            _ => {
                if uriOnExitSegmentNzNcOrScheme2A(state, first, memory) == 0 {
                    uriStopMallocA(state, memory);
                    return ::core::ptr::null::<::core::ffi::c_char>();
                }
                return uriParseUriTailA(state, first, afterLast, memory);
            }
        }
    };
}
unsafe extern "C" fn uriParseUriReferenceA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    if first >= afterLast {
        return afterLast;
    }
    match *first as ::core::ffi::c_int {
        65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104
        | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79
        | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86
        | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 => {
            (*(*state).uri).scheme.first = first;
            return uriParseSegmentNzNcOrScheme2A(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            );
        }
        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 33 | 36 | 38 | 39 | 40 | 41
        | 42 | 43 | 44 | 59 | 61 | 46 | 95 | 126 | 45 | 64 => {
            (*(*state).uri).scheme.first = first;
            return uriParseMustBeSegmentNzNcA(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            );
        }
        37 => {
            let afterPctEncoded: *const ::core::ffi::c_char = uriParsePctEncodedA(
                state,
                first,
                afterLast,
                memory,
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(afterPctEncoded.is_null()) {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            (*(*state).uri).scheme.first = first;
            return uriParseMustBeSegmentNzNcA(state, afterPctEncoded, afterLast, memory);
        }
        47 => {
            let afterPartHelperTwo: *const ::core::ffi::c_char = uriParsePartHelperTwoA(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(afterPartHelperTwo.is_null()) {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            return uriParseUriTailA(state, afterPartHelperTwo, afterLast, memory);
        }
        _ => return uriParseUriTailA(state, first, afterLast, memory),
    };
}
#[inline]
unsafe extern "C" fn uriParseUriTailA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    if first >= afterLast {
        return afterLast;
    }
    match *first as ::core::ffi::c_int {
        35 => {
            let afterQueryFrag: *const ::core::ffi::c_char = uriParseQueryFragA(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(afterQueryFrag.is_null()) {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            (*(*state).uri).fragment.first = first
                .offset(1 as ::core::ffi::c_int as isize);
            (*(*state).uri).fragment.afterLast = afterQueryFrag;
            return afterQueryFrag;
        }
        63 => {
            let afterQueryFrag_0: *const ::core::ffi::c_char = uriParseQueryFragA(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(afterQueryFrag_0.is_null()) {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            (*(*state).uri).query.first = first.offset(1 as ::core::ffi::c_int as isize);
            (*(*state).uri).query.afterLast = afterQueryFrag_0;
            return uriParseUriTailTwoA(state, afterQueryFrag_0, afterLast, memory);
        }
        _ => return first,
    };
}
#[inline]
unsafe extern "C" fn uriParseUriTailTwoA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    if first >= afterLast {
        return afterLast;
    }
    match *first as ::core::ffi::c_int {
        35 => {
            let afterQueryFrag: *const ::core::ffi::c_char = uriParseQueryFragA(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            ) as *const ::core::ffi::c_char;
            if php_zend_type_core::ptr_is_absent(afterQueryFrag.is_null()) {
                return ::core::ptr::null::<::core::ffi::c_char>();
            }
            (*(*state).uri).fragment.first = first
                .offset(1 as ::core::ffi::c_int as isize);
            (*(*state).uri).fragment.afterLast = afterQueryFrag;
            return afterQueryFrag;
        }
        _ => return first,
    };
}
unsafe extern "C" fn uriParseZeroMoreSlashSegsA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> *const ::core::ffi::c_char {
    loop {
        if first >= afterLast {
            return afterLast;
        }
        match *first as ::core::ffi::c_int {
            47 => {}
            _ => {
                break;
            }
        }
        let afterSegment: *const ::core::ffi::c_char = uriParseSegmentA(
            state,
            first.offset(1 as ::core::ffi::c_int as isize),
            afterLast,
            memory,
        ) as *const ::core::ffi::c_char;
        if php_zend_type_core::ptr_is_absent(afterSegment.is_null()) {
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        if uriPushPathSegmentA(
            state,
            first.offset(1 as ::core::ffi::c_int as isize),
            afterSegment,
            memory,
        ) == 0
        {
            uriStopMallocA(state, memory);
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        first = afterSegment;
    }
    return first;
}
#[inline]
unsafe extern "C" fn uriResetParserStateExceptUriA(mut state: *mut UriParserStateA) {
    let uriBackup: *mut UriUriA = (*state).uri;
    memset(
        state as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<UriParserStateA>() as size_t,
    );
    (*state).uri = uriBackup;
}
#[inline]
unsafe extern "C" fn uriPushPathSegmentA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let mut segment: *mut UriPathSegmentA = (*memory)
        .calloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        1 as size_t,
        ::core::mem::size_of::<UriPathSegmentA>() as size_t,
    ) as *mut UriPathSegmentA;
    if php_zend_type_core::ptr_is_absent(segment.is_null()) {
        return URI_FALSE;
    }
    if first == afterLast {
        (*segment).text.first = uriSafeToPointToA;
        (*segment).text.afterLast = uriSafeToPointToA;
    } else {
        (*segment).text.first = first;
        (*segment).text.afterLast = afterLast;
    }
    if (*(*state).uri).pathHead.is_null() {
        (*(*state).uri).pathHead = segment;
        (*(*state).uri).pathTail = segment;
    } else {
        (*(*(*state).uri).pathTail).next = segment as *mut UriPathSegmentStructA;
        (*(*state).uri).pathTail = segment;
    }
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriParseUriExA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return uriParseUriExMmA(
        state,
        first,
        afterLast,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
unsafe extern "C" fn uriParseUriExMmA(
    mut state: *mut UriParserStateA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    let mut afterUriReference: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut uri: *mut UriUriA = ::core::ptr::null_mut::<UriUriA>();
    if php_zend_type_core::ptr_is_absent(state.is_null()) || php_zend_type_core::ptr_is_absent(first.is_null()) || php_zend_type_core::ptr_is_absent(afterLast.is_null()) {
        return URI_ERROR_NULL;
    }
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    uri = (*state).uri;
    uriResetParserStateExceptUriA(state);
    uriResetUriA(uri);
    afterUriReference = uriParseUriReferenceA(state, first, afterLast, memory);
    if php_zend_type_core::ptr_is_absent(afterUriReference.is_null()) {
        if php_zend_type_core::ptr_is_present((*state).errorPos.is_null()) && (*state).errorPos > afterLast {
            (*state).errorPos = afterLast;
        }
        return (*state).errorCode;
    }
    if afterUriReference != afterLast {
        if afterUriReference < afterLast {
            uriStopSyntaxA(state, afterUriReference, memory);
        } else {
            uriStopSyntaxA(state, afterLast, memory);
        }
        return (*state).errorCode;
    }
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriParseUriA(
    mut state: *mut UriParserStateA,
    mut text: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(state.is_null()) || php_zend_type_core::ptr_is_absent(text.is_null()) {
        return URI_ERROR_NULL;
    }
    return uriParseUriExA(state, text, text.offset(strlen(text) as isize));
}
#[no_mangle]
pub unsafe extern "C" fn uriParseSingleUriA(
    mut uri: *mut UriUriA,
    mut text: *const ::core::ffi::c_char,
    mut errorPos: *mut *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return uriParseSingleUriExA(
        uri,
        text,
        ::core::ptr::null::<::core::ffi::c_char>(),
        errorPos,
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriParseSingleUriExA(
    mut uri: *mut UriUriA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut errorPos: *mut *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(afterLast.is_null()) && php_zend_type_core::ptr_is_present(first.is_null()) {
        afterLast = first.offset(strlen(first) as isize);
    }
    return uriParseSingleUriExMmA(
        uri,
        first,
        afterLast,
        errorPos,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriParseSingleUriExMmA(
    mut uri: *mut UriUriA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut errorPos: *mut *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    let mut state: UriParserStateA = UriParserStateStructA {
        uri: ::core::ptr::null_mut::<UriUriA>(),
        errorCode: 0,
        errorPos: ::core::ptr::null::<::core::ffi::c_char>(),
        reserved: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut res: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(uri.is_null()) || php_zend_type_core::ptr_is_absent(first.is_null()) || php_zend_type_core::ptr_is_absent(afterLast.is_null()) {
        return URI_ERROR_NULL;
    }
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    state.uri = uri;
    res = uriParseUriExMmA(&raw mut state, first, afterLast, memory);
    if res != URI_SUCCESS {
        if php_zend_type_core::ptr_is_present(errorPos.is_null()) {
            *errorPos = state.errorPos;
        }
        uriFreeUriMembersMmA(uri, memory);
    }
    return res;
}
#[no_mangle]
pub unsafe extern "C" fn uriFreeUriMembersA(mut uri: *mut UriUriA) {
    uriFreeUriMembersMmA(uri, ::core::ptr::null_mut::<UriMemoryManager>());
}
#[no_mangle]
pub unsafe extern "C" fn uriFreeUriMembersMmA(
    mut uri: *mut UriUriA,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(uri.is_null()) {
        return URI_ERROR_NULL;
    }
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    if php_zend_type_core::value_is_nonzero((*uri).owner) {
        if php_zend_type_core::ptr_is_present((*uri).scheme.first.is_null()) {
            if (*uri).scheme.first != (*uri).scheme.afterLast {
                (*memory)
                    .free
                    .expect(
                        "non-null function pointer",
                    )(
                    memory as *mut UriMemoryManagerStruct,
                    (*uri).scheme.first as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                );
            }
            (*uri).scheme.first = ::core::ptr::null::<::core::ffi::c_char>();
            (*uri).scheme.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
        }
        if php_zend_type_core::ptr_is_present((*uri).userInfo.first.is_null()) {
            if (*uri).userInfo.first != (*uri).userInfo.afterLast {
                (*memory)
                    .free
                    .expect(
                        "non-null function pointer",
                    )(
                    memory as *mut UriMemoryManagerStruct,
                    (*uri).userInfo.first as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                );
            }
            (*uri).userInfo.first = ::core::ptr::null::<::core::ffi::c_char>();
            (*uri).userInfo.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
        }
        if php_zend_type_core::ptr_is_present((*uri).hostData.ipFuture.first.is_null()) {
            (*uri).hostText.first = ::core::ptr::null::<::core::ffi::c_char>();
            (*uri).hostText.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
            if (*uri).hostData.ipFuture.first != (*uri).hostData.ipFuture.afterLast {
                (*memory)
                    .free
                    .expect(
                        "non-null function pointer",
                    )(
                    memory as *mut UriMemoryManagerStruct,
                    (*uri).hostData.ipFuture.first as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                );
            }
            (*uri).hostData.ipFuture.first = ::core::ptr::null::<::core::ffi::c_char>();
            (*uri).hostData.ipFuture.afterLast = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
        }
        if php_zend_type_core::ptr_is_present((*uri).hostText.first.is_null()) {
            if (*uri).hostText.first != (*uri).hostText.afterLast {
                (*memory)
                    .free
                    .expect(
                        "non-null function pointer",
                    )(
                    memory as *mut UriMemoryManagerStruct,
                    (*uri).hostText.first as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                );
            }
            (*uri).hostText.first = ::core::ptr::null::<::core::ffi::c_char>();
            (*uri).hostText.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
        }
    }
    if php_zend_type_core::ptr_is_present((*uri).hostData.ip4.is_null()) {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*uri).hostData.ip4 as *mut ::core::ffi::c_void,
        );
        (*uri).hostData.ip4 = ::core::ptr::null_mut::<UriIp4>();
    }
    if php_zend_type_core::ptr_is_present((*uri).hostData.ip6.is_null()) {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*uri).hostData.ip6 as *mut ::core::ffi::c_void,
        );
        (*uri).hostData.ip6 = ::core::ptr::null_mut::<UriIp6>();
    }
    if php_zend_type_core::value_is_nonzero((*uri).owner) && php_zend_type_core::ptr_is_present((*uri).portText.first.is_null()) {
        if (*uri).portText.first != (*uri).portText.afterLast {
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                (*uri).portText.first as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
            );
        }
        (*uri).portText.first = ::core::ptr::null::<::core::ffi::c_char>();
        (*uri).portText.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
    }
    uriFreeUriPathA(uri, memory);
    if php_zend_type_core::value_is_nonzero((*uri).owner) {
        if php_zend_type_core::ptr_is_present((*uri).query.first.is_null()) {
            if (*uri).query.first != (*uri).query.afterLast {
                (*memory)
                    .free
                    .expect(
                        "non-null function pointer",
                    )(
                    memory as *mut UriMemoryManagerStruct,
                    (*uri).query.first as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                );
            }
            (*uri).query.first = ::core::ptr::null::<::core::ffi::c_char>();
            (*uri).query.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
        }
        if php_zend_type_core::ptr_is_present((*uri).fragment.first.is_null()) {
            if (*uri).fragment.first != (*uri).fragment.afterLast {
                (*memory)
                    .free
                    .expect(
                        "non-null function pointer",
                    )(
                    memory as *mut UriMemoryManagerStruct,
                    (*uri).fragment.first as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                );
            }
            (*uri).fragment.first = ::core::ptr::null::<::core::ffi::c_char>();
            (*uri).fragment.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
        }
    }
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uri_TESTING_ONLY_ParseIpSixA(
    mut text: *const ::core::ffi::c_char,
) -> UriBool {
    let memory: *mut UriMemoryManager = &raw mut defaultMemoryManager;
    let mut uri: UriUriA = UriUriStructA {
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
    let mut parser: UriParserStateA = UriParserStateStructA {
        uri: ::core::ptr::null_mut::<UriUriA>(),
        errorCode: 0,
        errorPos: ::core::ptr::null::<::core::ffi::c_char>(),
        reserved: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let afterIpSix: *const ::core::ffi::c_char = text.offset(strlen(text) as isize);
    let mut res: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    uriResetUriA(&raw mut uri);
    parser.uri = &raw mut uri;
    uriResetParserStateExceptUriA(&raw mut parser);
    (*parser.uri).hostData.ip6 = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        (1 as size_t).wrapping_mul(::core::mem::size_of::<UriIp6>() as size_t),
    ) as *mut UriIp6;
    res = uriParseIPv6address2A(&raw mut parser, text, afterIpSix, memory);
    uriFreeUriMembersMmA(&raw mut uri, memory);
    return if res == afterIpSix { URI_TRUE } else { URI_FALSE };
}
#[no_mangle]
pub unsafe extern "C" fn uri_TESTING_ONLY_ParseIpFourA(
    mut text: *const ::core::ffi::c_char,
) -> UriBool {
    let mut octets: [::core::ffi::c_uchar; 4] = [0; 4];
    let mut res: ::core::ffi::c_int = uriParseIpFourAddressA(
        &raw mut octets as *mut ::core::ffi::c_uchar,
        text,
        text.offset(strlen(text) as isize),
    );
    return if res == URI_SUCCESS { URI_TRUE } else { URI_FALSE };
}
#[inline]
unsafe extern "C" fn uriStopSyntaxW(
    mut state: *mut UriParserStateW,
    mut errorPos: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) {
    uriFreeUriMembersMmW((*state).uri, memory);
    (*state).errorPos = errorPos;
    (*state).errorCode = URI_ERROR_SYNTAX;
}
#[inline]
unsafe extern "C" fn uriStopMallocW(
    mut state: *mut UriParserStateW,
    mut memory: *mut UriMemoryManager,
) {
    uriFreeUriMembersMmW((*state).uri, memory);
    (*state).errorPos = ::core::ptr::null::<wchar_t>();
    (*state).errorCode = URI_ERROR_MALLOC;
}
#[inline]
unsafe extern "C" fn uriParseAuthorityW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    if first >= afterLast {
        (*(*state).uri).hostText.first = uriSafeToPointToW;
        (*(*state).uri).hostText.afterLast = uriSafeToPointToW;
        return afterLast;
    }
    match *first {
        91 => {
            let afterIpLit2: *const wchar_t = uriParseIpLit2W(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            ) as *const wchar_t;
            if php_zend_type_core::ptr_is_absent(afterIpLit2.is_null()) {
                return ::core::ptr::null::<wchar_t>();
            }
            (*(*state).uri).hostText.first = first
                .offset(1 as ::core::ffi::c_int as isize);
            return uriParseAuthorityTwoW(state, afterIpLit2, afterLast);
        }
        65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104
        | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79
        | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86
        | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54
        | 55 | 56 | 57 | 45 | 46 | 95 | 126 | 33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44
        | 59 | 61 | 58 | 64 | 37 => {
            (*(*state).uri).userInfo.first = first;
            return uriParseOwnHostUserInfoNzW(state, first, afterLast, memory);
        }
        _ => {
            (*(*state).uri).hostText.first = uriSafeToPointToW;
            (*(*state).uri).hostText.afterLast = uriSafeToPointToW;
            return first;
        }
    };
}
#[inline]
unsafe extern "C" fn uriParseAuthorityTwoW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> *const wchar_t {
    if first >= afterLast {
        return afterLast;
    }
    match *first {
        58 => {
            let afterPort: *const wchar_t = uriParsePortW(
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
            ) as *const wchar_t;
            if php_zend_type_core::ptr_is_absent(afterPort.is_null()) {
                return ::core::ptr::null::<wchar_t>();
            }
            (*(*state).uri).portText.first = first
                .offset(1 as ::core::ffi::c_int as isize);
            (*(*state).uri).portText.afterLast = afterPort;
            return afterPort;
        }
        _ => return first,
    };
}
unsafe extern "C" fn uriParseHexZeroW(
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> *const wchar_t {
    loop {
        if first >= afterLast {
            return afterLast;
        }
        match *first {
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98 | 99 | 100 | 101
            | 102 | 65 | 66 | 67 | 68 | 69 | 70 => {}
            _ => {
                break;
            }
        }
        first = first.offset(1 as ::core::ffi::c_int as isize);
    }
    return first;
}
#[inline]
unsafe extern "C" fn uriParseHierPartW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    if first >= afterLast {
        return afterLast;
    }
    match *first {
        65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104
        | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79
        | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86
        | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54
        | 55 | 56 | 57 | 45 | 46 | 95 | 126 | 33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44
        | 59 | 61 | 58 | 64 | 37 => {
            return uriParsePathRootlessW(state, first, afterLast, memory);
        }
        47 => {
            return uriParsePartHelperTwoW(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            );
        }
        _ => return first,
    };
}
unsafe extern "C" fn uriParseIpFutLoopW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    let originalFirst: *const wchar_t = first;
    while first < afterLast {
        match *first {
            58 | 33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 59 | 61 | 65 | 66 | 67 | 68
            | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104 | 72 | 105 | 73
            | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79 | 112 | 80
            | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86 | 119 | 87
            | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56
            | 57 | 45 | 46 | 95 | 126 => {}
            _ => {
                break;
            }
        }
        first = first.offset(1 as ::core::ffi::c_int as isize);
    }
    if first == originalFirst {
        uriStopSyntaxW(state, first, memory);
        return ::core::ptr::null::<wchar_t>();
    }
    return first;
}
unsafe extern "C" fn uriParseIpFutureW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    if first >= afterLast {
        uriStopSyntaxW(state, afterLast, memory);
        return ::core::ptr::null::<wchar_t>();
    }
    if (afterLast.offset_from(first) as ::core::ffi::c_long) < 2 as ::core::ffi::c_long {
        uriStopSyntaxW(state, afterLast, memory);
        return ::core::ptr::null::<wchar_t>();
    }
    match *first.offset(1 as ::core::ffi::c_int as isize) {
        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98 | 99 | 100 | 101 | 102
        | 65 | 66 | 67 | 68 | 69 | 70 => {
            let mut afterIpFutLoop: *const wchar_t = ::core::ptr::null::<wchar_t>();
            let afterHexZero: *const wchar_t = uriParseHexZeroW(
                first.offset(2 as ::core::ffi::c_int as isize),
                afterLast,
            ) as *const wchar_t;
            if php_zend_type_core::ptr_is_absent(afterHexZero.is_null()) {
                return ::core::ptr::null::<wchar_t>();
            }
            if afterHexZero >= afterLast {
                uriStopSyntaxW(state, afterLast, memory);
                return ::core::ptr::null::<wchar_t>();
            }
            if *afterHexZero != '.' as i32 {
                uriStopSyntaxW(state, afterHexZero, memory);
                return ::core::ptr::null::<wchar_t>();
            }
            (*(*state).uri).hostText.first = first;
            (*(*state).uri).hostData.ipFuture.first = first;
            afterIpFutLoop = uriParseIpFutLoopW(
                state,
                afterHexZero.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            );
            if php_zend_type_core::ptr_is_absent(afterIpFutLoop.is_null()) {
                return ::core::ptr::null::<wchar_t>();
            }
            (*(*state).uri).hostText.afterLast = afterIpFutLoop;
            (*(*state).uri).hostData.ipFuture.afterLast = afterIpFutLoop;
            return afterIpFutLoop;
        }
        _ => {
            uriStopSyntaxW(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                memory,
            );
            return ::core::ptr::null::<wchar_t>();
        }
    };
}
#[inline]
unsafe extern "C" fn uriParseIpLit2W(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    if first >= afterLast {
        uriStopSyntaxW(state, afterLast, memory);
        return ::core::ptr::null::<wchar_t>();
    }
    match *first {
        118 | 86 => {
            let afterIpFuture: *const wchar_t = uriParseIpFutureW(
                state,
                first,
                afterLast,
                memory,
            ) as *const wchar_t;
            if php_zend_type_core::ptr_is_absent(afterIpFuture.is_null()) {
                return ::core::ptr::null::<wchar_t>();
            }
            if afterIpFuture >= afterLast {
                uriStopSyntaxW(state, afterLast, memory);
                return ::core::ptr::null::<wchar_t>();
            }
            if *afterIpFuture != ']' as i32 {
                uriStopSyntaxW(state, afterIpFuture, memory);
                return ::core::ptr::null::<wchar_t>();
            }
            return afterIpFuture.offset(1 as ::core::ffi::c_int as isize);
        }
        58 | 93 | 48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98 | 99 | 100
        | 101 | 102 | 65 | 66 | 67 | 68 | 69 | 70 => {
            (*(*state).uri).hostData.ip6 = (*memory)
                .malloc
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                (1 as size_t).wrapping_mul(::core::mem::size_of::<UriIp6>() as size_t),
            ) as *mut UriIp6;
            if (*(*state).uri).hostData.ip6.is_null() {
                uriStopMallocW(state, memory);
                return ::core::ptr::null::<wchar_t>();
            }
            return uriParseIPv6address2W(state, first, afterLast, memory);
        }
        _ => {
            uriStopSyntaxW(state, first, memory);
            return ::core::ptr::null::<wchar_t>();
        }
    };
}
unsafe extern "C" fn uriParseIPv6address2W(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    let mut zipperEver: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut quadsDone: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut digitCount: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut digitHistory: [::core::ffi::c_uchar; 4] = [0; 4];
    let mut ip4OctetsDone: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut quadsAfterZipper: [::core::ffi::c_uchar; 14] = [0; 14];
    let mut quadsAfterZipperCount: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    loop {
        if first >= afterLast {
            uriStopSyntaxW(state, afterLast, memory);
            return ::core::ptr::null::<wchar_t>();
        }
        if ip4OctetsDone > 0 as ::core::ffi::c_int {
            loop {
                match *first {
                    48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                        if digitCount == 4 as ::core::ffi::c_int {
                            uriStopSyntaxW(state, first, memory);
                            return ::core::ptr::null::<wchar_t>();
                        }
                        let fresh1 = digitCount;
                        digitCount = digitCount + 1;
                        digitHistory[fresh1 as usize] = (9 as wchar_t)
                            .wrapping_add(*first)
                            .wrapping_sub('9' as i32) as ::core::ffi::c_uchar;
                    }
                    46 => {
                        if ip4OctetsDone == 4 as ::core::ffi::c_int
                            || digitCount == 0 as ::core::ffi::c_int
                            || digitCount == 4 as ::core::ffi::c_int
                        {
                            uriStopSyntaxW(state, first, memory);
                            return ::core::ptr::null::<wchar_t>();
                        } else if digitCount > 1 as ::core::ffi::c_int
                            && digitHistory[0 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                        {
                            uriStopSyntaxW(
                                state,
                                first.offset(-(digitCount as isize)),
                                memory,
                            );
                            return ::core::ptr::null::<wchar_t>();
                        } else if digitCount == 3 as ::core::ffi::c_int
                            && 100 as ::core::ffi::c_int
                                * digitHistory[0 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_int
                                + 10 as ::core::ffi::c_int
                                    * digitHistory[1 as ::core::ffi::c_int as usize]
                                        as ::core::ffi::c_int
                                + digitHistory[2 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_int > 255 as ::core::ffi::c_int
                        {
                            if digitHistory[0 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int > 2 as ::core::ffi::c_int
                            {
                                uriStopSyntaxW(
                                    state,
                                    first.offset(-(3 as ::core::ffi::c_int as isize)),
                                    memory,
                                );
                            } else if digitHistory[1 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int > 5 as ::core::ffi::c_int
                            {
                                uriStopSyntaxW(
                                    state,
                                    first.offset(-(2 as ::core::ffi::c_int as isize)),
                                    memory,
                                );
                            } else {
                                uriStopSyntaxW(
                                    state,
                                    first.offset(-(1 as ::core::ffi::c_int as isize)),
                                    memory,
                                );
                            }
                            return ::core::ptr::null::<wchar_t>();
                        }
                        (*(*(*state).uri).hostData.ip6)
                            .data[(16 as ::core::ffi::c_int - 4 as ::core::ffi::c_int
                            + ip4OctetsDone) as usize] = uriGetOctetValue(
                            &raw mut digitHistory as *mut ::core::ffi::c_uchar,
                            digitCount,
                        );
                        digitCount = 0 as ::core::ffi::c_int;
                        ip4OctetsDone += 1;
                    }
                    93 => {
                        if ip4OctetsDone != 3 as ::core::ffi::c_int
                            || digitCount == 0 as ::core::ffi::c_int
                            || digitCount == 4 as ::core::ffi::c_int
                        {
                            uriStopSyntaxW(state, first, memory);
                            return ::core::ptr::null::<wchar_t>();
                        } else if digitCount > 1 as ::core::ffi::c_int
                            && digitHistory[0 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                        {
                            uriStopSyntaxW(
                                state,
                                first.offset(-(digitCount as isize)),
                                memory,
                            );
                            return ::core::ptr::null::<wchar_t>();
                        } else if digitCount == 3 as ::core::ffi::c_int
                            && 100 as ::core::ffi::c_int
                                * digitHistory[0 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_int
                                + 10 as ::core::ffi::c_int
                                    * digitHistory[1 as ::core::ffi::c_int as usize]
                                        as ::core::ffi::c_int
                                + digitHistory[2 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_int > 255 as ::core::ffi::c_int
                        {
                            if digitHistory[0 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int > 2 as ::core::ffi::c_int
                            {
                                uriStopSyntaxW(
                                    state,
                                    first.offset(-(3 as ::core::ffi::c_int as isize)),
                                    memory,
                                );
                            } else if digitHistory[1 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int > 5 as ::core::ffi::c_int
                            {
                                uriStopSyntaxW(
                                    state,
                                    first.offset(-(2 as ::core::ffi::c_int as isize)),
                                    memory,
                                );
                            } else {
                                uriStopSyntaxW(
                                    state,
                                    first.offset(-(1 as ::core::ffi::c_int as isize)),
                                    memory,
                                );
                            }
                            return ::core::ptr::null::<wchar_t>();
                        }
                        (*(*state).uri).hostText.afterLast = first;
                        memcpy(
                            (&raw mut (*(*(*state).uri).hostData.ip6).data
                                as *mut ::core::ffi::c_uchar)
                                .offset(16 as ::core::ffi::c_int as isize)
                                .offset(-(4 as ::core::ffi::c_int as isize))
                                .offset(
                                    -((2 as ::core::ffi::c_int * quadsAfterZipperCount)
                                        as isize),
                                ) as *mut ::core::ffi::c_void,
                            &raw mut quadsAfterZipper as *mut ::core::ffi::c_uchar
                                as *const ::core::ffi::c_void,
                            (2 as ::core::ffi::c_int * quadsAfterZipperCount) as size_t,
                        );
                        (*(*(*state).uri).hostData.ip6)
                            .data[(16 as ::core::ffi::c_int - 4 as ::core::ffi::c_int
                            + 3 as ::core::ffi::c_int) as usize] = uriGetOctetValue(
                            &raw mut digitHistory as *mut ::core::ffi::c_uchar,
                            digitCount,
                        );
                        return first.offset(1 as ::core::ffi::c_int as isize);
                    }
                    _ => {
                        uriStopSyntaxW(state, first, memory);
                        return ::core::ptr::null::<wchar_t>();
                    }
                }
                first = first.offset(1);
                if first >= afterLast {
                    uriStopSyntaxW(state, afterLast, memory);
                    return ::core::ptr::null::<wchar_t>();
                }
            }
        } else {
            let mut letterAmong: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            let mut walking: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
            loop {
                match *first {
                    97 | 98 | 99 | 100 | 101 | 102 => {
                        letterAmong = 1 as ::core::ffi::c_int;
                        if digitCount == 4 as ::core::ffi::c_int {
                            uriStopSyntaxW(state, first, memory);
                            return ::core::ptr::null::<wchar_t>();
                        }
                        digitHistory[digitCount as usize] = (15 as wchar_t)
                            .wrapping_add(*first)
                            .wrapping_sub('f' as i32) as ::core::ffi::c_uchar;
                        digitCount += 1;
                    }
                    65 | 66 | 67 | 68 | 69 | 70 => {
                        letterAmong = 1 as ::core::ffi::c_int;
                        if digitCount == 4 as ::core::ffi::c_int {
                            uriStopSyntaxW(state, first, memory);
                            return ::core::ptr::null::<wchar_t>();
                        }
                        digitHistory[digitCount as usize] = (15 as wchar_t)
                            .wrapping_add(*first)
                            .wrapping_sub('F' as i32) as ::core::ffi::c_uchar;
                        digitCount += 1;
                    }
                    48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                        if digitCount == 4 as ::core::ffi::c_int {
                            uriStopSyntaxW(state, first, memory);
                            return ::core::ptr::null::<wchar_t>();
                        }
                        digitHistory[digitCount as usize] = (9 as wchar_t)
                            .wrapping_add(*first)
                            .wrapping_sub('9' as i32) as ::core::ffi::c_uchar;
                        digitCount += 1;
                    }
                    58 => {
                        let mut setZipper: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                        if digitCount > 0 as ::core::ffi::c_int {
                            if php_zend_type_core::value_is_nonzero(zipperEver) {
                                uriWriteQuadToDoubleByte(
                                    &raw mut digitHistory as *mut ::core::ffi::c_uchar,
                                    digitCount,
                                    (&raw mut quadsAfterZipper as *mut ::core::ffi::c_uchar)
                                        .offset(
                                            (2 as ::core::ffi::c_int * quadsAfterZipperCount) as isize,
                                        ),
                                );
                                quadsAfterZipperCount += 1;
                            } else {
                                uriWriteQuadToDoubleByte(
                                    &raw mut digitHistory as *mut ::core::ffi::c_uchar,
                                    digitCount,
                                    (&raw mut (*(*(*state).uri).hostData.ip6).data
                                        as *mut ::core::ffi::c_uchar)
                                        .offset((2 as ::core::ffi::c_int * quadsDone) as isize),
                                );
                            }
                            quadsDone += 1;
                            digitCount = 0 as ::core::ffi::c_int;
                        }
                        letterAmong = 0 as ::core::ffi::c_int;
                        if quadsDone >= 8 as ::core::ffi::c_int - zipperEver {
                            uriStopSyntaxW(state, first, memory);
                            return ::core::ptr::null::<wchar_t>();
                        }
                        if (afterLast.offset_from(first) as ::core::ffi::c_long)
                            < 2 as ::core::ffi::c_long
                        {
                            uriStopSyntaxW(state, afterLast, memory);
                            return ::core::ptr::null::<wchar_t>();
                        }
                        if *first.offset(1 as ::core::ffi::c_int as isize) == ':' as i32
                        {
                            let resetOffset: ::core::ffi::c_int = 2 as ::core::ffi::c_int
                                * (quadsDone
                                    + (digitCount > 0 as ::core::ffi::c_int)
                                        as ::core::ffi::c_int);
                            first = first.offset(1);
                            if php_zend_type_core::value_is_nonzero(zipperEver) {
                                uriStopSyntaxW(state, first, memory);
                                return ::core::ptr::null::<wchar_t>();
                            }
                            memset(
                                (&raw mut (*(*(*state).uri).hostData.ip6).data
                                    as *mut ::core::ffi::c_uchar)
                                    .offset(resetOffset as isize) as *mut ::core::ffi::c_void,
                                0 as ::core::ffi::c_int,
                                (16 as ::core::ffi::c_int - resetOffset) as size_t,
                            );
                            setZipper = 1 as ::core::ffi::c_int;
                            if (afterLast.offset_from(first) as ::core::ffi::c_long)
                                < 2 as ::core::ffi::c_long
                            {
                                uriStopSyntaxW(state, afterLast, memory);
                                return ::core::ptr::null::<wchar_t>();
                            }
                            if *first.offset(1 as ::core::ffi::c_int as isize)
                                == ':' as i32
                            {
                                uriStopSyntaxW(
                                    state,
                                    first.offset(1 as ::core::ffi::c_int as isize),
                                    memory,
                                );
                                return ::core::ptr::null::<wchar_t>();
                            }
                        } else if quadsDone == 0 as ::core::ffi::c_int
                            || *first.offset(1 as ::core::ffi::c_int as isize)
                                == ']' as i32
                        {
                            uriStopSyntaxW(state, first, memory);
                            return ::core::ptr::null::<wchar_t>();
                        }
                        if php_zend_type_core::value_is_nonzero(setZipper) {
                            zipperEver = 1 as ::core::ffi::c_int;
                        }
                    }
                    46 => {
                        if quadsDone + zipperEver > 6 as ::core::ffi::c_int
                            || php_zend_type_core::value_is_zero(zipperEver) && quadsDone < 6 as ::core::ffi::c_int
                            || php_zend_type_core::value_is_nonzero(letterAmong) || digitCount == 0 as ::core::ffi::c_int
                            || digitCount == 4 as ::core::ffi::c_int
                        {
                            uriStopSyntaxW(state, first, memory);
                            return ::core::ptr::null::<wchar_t>();
                        } else if digitCount > 1 as ::core::ffi::c_int
                            && digitHistory[0 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                        {
                            uriStopSyntaxW(
                                state,
                                first.offset(-(digitCount as isize)),
                                memory,
                            );
                            return ::core::ptr::null::<wchar_t>();
                        } else if digitCount == 3 as ::core::ffi::c_int
                            && 100 as ::core::ffi::c_int
                                * digitHistory[0 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_int
                                + 10 as ::core::ffi::c_int
                                    * digitHistory[1 as ::core::ffi::c_int as usize]
                                        as ::core::ffi::c_int
                                + digitHistory[2 as ::core::ffi::c_int as usize]
                                    as ::core::ffi::c_int > 255 as ::core::ffi::c_int
                        {
                            if digitHistory[0 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int > 2 as ::core::ffi::c_int
                            {
                                uriStopSyntaxW(
                                    state,
                                    first.offset(-(3 as ::core::ffi::c_int as isize)),
                                    memory,
                                );
                            } else if digitHistory[1 as ::core::ffi::c_int as usize]
                                as ::core::ffi::c_int > 5 as ::core::ffi::c_int
                            {
                                uriStopSyntaxW(
                                    state,
                                    first.offset(-(2 as ::core::ffi::c_int as isize)),
                                    memory,
                                );
                            } else {
                                uriStopSyntaxW(
                                    state,
                                    first.offset(-(1 as ::core::ffi::c_int as isize)),
                                    memory,
                                );
                            }
                            return ::core::ptr::null::<wchar_t>();
                        }
                        (*(*(*state).uri).hostData.ip6)
                            .data[(16 as ::core::ffi::c_int - 4 as ::core::ffi::c_int)
                            as usize] = uriGetOctetValue(
                            &raw mut digitHistory as *mut ::core::ffi::c_uchar,
                            digitCount,
                        );
                        digitCount = 0 as ::core::ffi::c_int;
                        ip4OctetsDone = 1 as ::core::ffi::c_int;
                        walking = 0 as ::core::ffi::c_int;
                    }
                    93 => {
                        if php_zend_type_core::value_is_zero(zipperEver)
                            && !(quadsDone == 7 as ::core::ffi::c_int
                                && digitCount > 0 as ::core::ffi::c_int)
                        {
                            uriStopSyntaxW(state, first, memory);
                            return ::core::ptr::null::<wchar_t>();
                        }
                        if digitCount > 0 as ::core::ffi::c_int {
                            if php_zend_type_core::value_is_nonzero(zipperEver) {
                                if quadsDone >= 7 as ::core::ffi::c_int {
                                    uriStopSyntaxW(state, first, memory);
                                    return ::core::ptr::null::<wchar_t>();
                                }
                                uriWriteQuadToDoubleByte(
                                    &raw mut digitHistory as *mut ::core::ffi::c_uchar,
                                    digitCount,
                                    (&raw mut quadsAfterZipper as *mut ::core::ffi::c_uchar)
                                        .offset(
                                            (2 as ::core::ffi::c_int * quadsAfterZipperCount) as isize,
                                        ),
                                );
                                quadsAfterZipperCount += 1;
                            } else {
                                uriWriteQuadToDoubleByte(
                                    &raw mut digitHistory as *mut ::core::ffi::c_uchar,
                                    digitCount,
                                    (&raw mut (*(*(*state).uri).hostData.ip6).data
                                        as *mut ::core::ffi::c_uchar)
                                        .offset((2 as ::core::ffi::c_int * quadsDone) as isize),
                                );
                            }
                        }
                        memcpy(
                            (&raw mut (*(*(*state).uri).hostData.ip6).data
                                as *mut ::core::ffi::c_uchar)
                                .offset(16 as ::core::ffi::c_int as isize)
                                .offset(
                                    -((2 as ::core::ffi::c_int * quadsAfterZipperCount)
                                        as isize),
                                ) as *mut ::core::ffi::c_void,
                            &raw mut quadsAfterZipper as *mut ::core::ffi::c_uchar
                                as *const ::core::ffi::c_void,
                            (2 as ::core::ffi::c_int * quadsAfterZipperCount) as size_t,
                        );
                        (*(*state).uri).hostText.afterLast = first;
                        return first.offset(1 as ::core::ffi::c_int as isize);
                    }
                    _ => {
                        uriStopSyntaxW(state, first, memory);
                        return ::core::ptr::null::<wchar_t>();
                    }
                }
                first = first.offset(1);
                if first >= afterLast {
                    uriStopSyntaxW(state, afterLast, memory);
                    return ::core::ptr::null::<wchar_t>();
                }
                if !(php_zend_type_core::value_is_nonzero(walking)) {
                    break;
                }
            }
        }
    };
}
unsafe extern "C" fn uriParseMustBeSegmentNzNcW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    loop {
        if first >= afterLast {
            if uriPushPathSegmentW(state, (*(*state).uri).scheme.first, first, memory)
                == 0
            {
                uriStopMallocW(state, memory);
                return ::core::ptr::null::<wchar_t>();
            }
            (*(*state).uri).scheme.first = ::core::ptr::null::<wchar_t>();
            return afterLast;
        }
        match *first {
            37 => {
                let afterPctEncoded: *const wchar_t = uriParsePctEncodedW(
                    state,
                    first,
                    afterLast,
                    memory,
                ) as *const wchar_t;
                if php_zend_type_core::ptr_is_absent(afterPctEncoded.is_null()) {
                    return ::core::ptr::null::<wchar_t>();
                }
                first = afterPctEncoded;
            }
            64 | 33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 59 | 61 | 65 | 66 | 67 | 68
            | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104 | 72 | 105 | 73
            | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79 | 112 | 80
            | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86 | 119 | 87
            | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56
            | 57 | 45 | 46 | 95 | 126 => {
                first = first.offset(1 as ::core::ffi::c_int as isize);
            }
            47 => {
                let mut afterZeroMoreSlashSegs: *const wchar_t = ::core::ptr::null::<
                    wchar_t,
                >();
                let mut afterSegment: *const wchar_t = ::core::ptr::null::<wchar_t>();
                if uriPushPathSegmentW(
                    state,
                    (*(*state).uri).scheme.first,
                    first,
                    memory,
                ) == 0
                {
                    uriStopMallocW(state, memory);
                    return ::core::ptr::null::<wchar_t>();
                }
                (*(*state).uri).scheme.first = ::core::ptr::null::<wchar_t>();
                afterSegment = uriParseSegmentW(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterLast,
                    memory,
                );
                if php_zend_type_core::ptr_is_absent(afterSegment.is_null()) {
                    return ::core::ptr::null::<wchar_t>();
                }
                if uriPushPathSegmentW(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterSegment,
                    memory,
                ) == 0
                {
                    uriStopMallocW(state, memory);
                    return ::core::ptr::null::<wchar_t>();
                }
                afterZeroMoreSlashSegs = uriParseZeroMoreSlashSegsW(
                    state,
                    afterSegment,
                    afterLast,
                    memory,
                );
                if php_zend_type_core::ptr_is_absent(afterZeroMoreSlashSegs.is_null()) {
                    return ::core::ptr::null::<wchar_t>();
                }
                return uriParseUriTailW(
                    state,
                    afterZeroMoreSlashSegs,
                    afterLast,
                    memory,
                );
            }
            _ => {
                if uriPushPathSegmentW(
                    state,
                    (*(*state).uri).scheme.first,
                    first,
                    memory,
                ) == 0
                {
                    uriStopMallocW(state, memory);
                    return ::core::ptr::null::<wchar_t>();
                }
                (*(*state).uri).scheme.first = ::core::ptr::null::<wchar_t>();
                return uriParseUriTailW(state, first, afterLast, memory);
            }
        }
    };
}
#[inline]
unsafe extern "C" fn uriParseOwnHostW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    if first >= afterLast {
        (*(*state).uri).hostText.afterLast = afterLast;
        return afterLast;
    }
    match *first {
        91 => {
            let afterIpLit2: *const wchar_t = uriParseIpLit2W(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            ) as *const wchar_t;
            if php_zend_type_core::ptr_is_absent(afterIpLit2.is_null()) {
                return ::core::ptr::null::<wchar_t>();
            }
            (*(*state).uri).hostText.first = first
                .offset(1 as ::core::ffi::c_int as isize);
            return uriParseAuthorityTwoW(state, afterIpLit2, afterLast);
        }
        _ => return uriParseOwnHost2W(state, first, afterLast, memory),
    };
}
#[inline]
unsafe extern "C" fn uriOnExitOwnHost2W(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    (*(*state).uri).hostText.afterLast = first;
    (*(*state).uri).hostData.ip4 = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        (1 as size_t).wrapping_mul(::core::mem::size_of::<UriIp4>() as size_t),
    ) as *mut UriIp4;
    if (*(*state).uri).hostData.ip4.is_null() {
        return URI_FALSE;
    }
    if uriParseIpFourAddressW(
        &raw mut (*(*(*state).uri).hostData.ip4).data as *mut ::core::ffi::c_uchar,
        (*(*state).uri).hostText.first,
        (*(*state).uri).hostText.afterLast,
    ) != 0
    {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*(*state).uri).hostData.ip4 as *mut ::core::ffi::c_void,
        );
        (*(*state).uri).hostData.ip4 = ::core::ptr::null_mut::<UriIp4>();
    }
    return URI_TRUE;
}
unsafe extern "C" fn uriParseOwnHost2W(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    loop {
        if first >= afterLast {
            if uriOnExitOwnHost2W(state, first, memory) == 0 {
                uriStopMallocW(state, memory);
                return ::core::ptr::null::<wchar_t>();
            }
            return afterLast;
        }
        match *first {
            37 | 33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 59 | 61 | 65 | 66 | 67 | 68
            | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104 | 72 | 105 | 73
            | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79 | 112 | 80
            | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86 | 119 | 87
            | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56
            | 57 | 45 | 46 | 95 | 126 => {}
            _ => {
                break;
            }
        }
        let afterPctSubUnres: *const wchar_t = uriParsePctSubUnresW(
            state,
            first,
            afterLast,
            memory,
        ) as *const wchar_t;
        if php_zend_type_core::ptr_is_absent(afterPctSubUnres.is_null()) {
            return ::core::ptr::null::<wchar_t>();
        }
        first = afterPctSubUnres;
    }
    if uriOnExitOwnHost2W(state, first, memory) == 0 {
        uriStopMallocW(state, memory);
        return ::core::ptr::null::<wchar_t>();
    }
    return uriParseAuthorityTwoW(state, first, afterLast);
}
#[inline]
unsafe extern "C" fn uriOnExitOwnHostUserInfoW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    (*(*state).uri).hostText.first = (*(*state).uri).userInfo.first;
    (*(*state).uri).userInfo.first = ::core::ptr::null::<wchar_t>();
    (*(*state).uri).hostText.afterLast = first;
    (*(*state).uri).hostData.ip4 = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        (1 as size_t).wrapping_mul(::core::mem::size_of::<UriIp4>() as size_t),
    ) as *mut UriIp4;
    if (*(*state).uri).hostData.ip4.is_null() {
        return URI_FALSE;
    }
    if uriParseIpFourAddressW(
        &raw mut (*(*(*state).uri).hostData.ip4).data as *mut ::core::ffi::c_uchar,
        (*(*state).uri).hostText.first,
        (*(*state).uri).hostText.afterLast,
    ) != 0
    {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*(*state).uri).hostData.ip4 as *mut ::core::ffi::c_void,
        );
        (*(*state).uri).hostData.ip4 = ::core::ptr::null_mut::<UriIp4>();
    }
    return URI_TRUE;
}
unsafe extern "C" fn uriParseOwnHostUserInfoNzW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    let originalFirst: *const wchar_t = first;
    while first < afterLast {
        match *first {
            37 | 33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 59 | 61 | 65 | 66 | 67 | 68
            | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104 | 72 | 105 | 73
            | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79 | 112 | 80
            | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86 | 119 | 87
            | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56
            | 57 | 45 | 46 | 95 | 126 => {}
            _ => {
                break;
            }
        }
        let afterPctSubUnres: *const wchar_t = uriParsePctSubUnresW(
            state,
            first,
            afterLast,
            memory,
        ) as *const wchar_t;
        if php_zend_type_core::ptr_is_absent(afterPctSubUnres.is_null()) {
            return ::core::ptr::null::<wchar_t>();
        }
        first = afterPctSubUnres;
    }
    if first < afterLast {
        match *first {
            58 => {
                (*(*state).uri).hostText.afterLast = first;
                (*(*state).uri).portText.first = first
                    .offset(1 as ::core::ffi::c_int as isize);
                return uriParseOwnPortUserInfoW(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterLast,
                    memory,
                );
            }
            64 => {
                (*(*state).uri).userInfo.afterLast = first;
                (*(*state).uri).hostText.first = first
                    .offset(1 as ::core::ffi::c_int as isize);
                return uriParseOwnHostW(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterLast,
                    memory,
                );
            }
            _ => {}
        }
    }
    if first == originalFirst {
        uriStopSyntaxW(state, afterLast, memory);
        return ::core::ptr::null::<wchar_t>();
    }
    if uriOnExitOwnHostUserInfoW(state, first, memory) == 0 {
        uriStopMallocW(state, memory);
        return ::core::ptr::null::<wchar_t>();
    }
    return first;
}
#[inline]
unsafe extern "C" fn uriOnExitOwnPortUserInfoW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    (*(*state).uri).hostText.first = (*(*state).uri).userInfo.first;
    (*(*state).uri).userInfo.first = ::core::ptr::null::<wchar_t>();
    (*(*state).uri).portText.afterLast = first;
    (*(*state).uri).hostData.ip4 = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        (1 as size_t).wrapping_mul(::core::mem::size_of::<UriIp4>() as size_t),
    ) as *mut UriIp4;
    if (*(*state).uri).hostData.ip4.is_null() {
        return URI_FALSE;
    }
    if uriParseIpFourAddressW(
        &raw mut (*(*(*state).uri).hostData.ip4).data as *mut ::core::ffi::c_uchar,
        (*(*state).uri).hostText.first,
        (*(*state).uri).hostText.afterLast,
    ) != 0
    {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*(*state).uri).hostData.ip4 as *mut ::core::ffi::c_void,
        );
        (*(*state).uri).hostData.ip4 = ::core::ptr::null_mut::<UriIp4>();
    }
    return URI_TRUE;
}
unsafe extern "C" fn uriParseOwnPortUserInfoW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    let mut afterPct: *const wchar_t = ::core::ptr::null::<wchar_t>();
    loop {
        if first >= afterLast {
            if uriOnExitOwnPortUserInfoW(state, first, memory) == 0 {
                uriStopMallocW(state, memory);
                return ::core::ptr::null::<wchar_t>();
            }
            return afterLast;
        }
        match *first {
            33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 59 | 61 | 45 | 46 | 95 | 126
            | 58 | 65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103
            | 71 | 104 | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110
            | 78 | 111 | 79 | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117
            | 85 | 118 | 86 | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 => {
                (*(*state).uri).hostText.afterLast = ::core::ptr::null::<wchar_t>();
                (*(*state).uri).portText.first = ::core::ptr::null::<wchar_t>();
                return uriParseOwnUserInfoW(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterLast,
                    memory,
                );
            }
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                first = first.offset(1 as ::core::ffi::c_int as isize);
            }
            37 => {
                (*(*state).uri).portText.first = ::core::ptr::null::<wchar_t>();
                afterPct = uriParsePctEncodedW(state, first, afterLast, memory)
                    as *const wchar_t;
                if php_zend_type_core::ptr_is_absent(afterPct.is_null()) {
                    return ::core::ptr::null::<wchar_t>();
                }
                return uriParseOwnUserInfoW(state, afterPct, afterLast, memory);
            }
            64 => {
                (*(*state).uri).hostText.afterLast = ::core::ptr::null::<wchar_t>();
                (*(*state).uri).portText.first = ::core::ptr::null::<wchar_t>();
                (*(*state).uri).userInfo.afterLast = first;
                (*(*state).uri).hostText.first = first
                    .offset(1 as ::core::ffi::c_int as isize);
                return uriParseOwnHostW(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterLast,
                    memory,
                );
            }
            _ => {
                if uriOnExitOwnPortUserInfoW(state, first, memory) == 0 {
                    uriStopMallocW(state, memory);
                    return ::core::ptr::null::<wchar_t>();
                }
                return first;
            }
        }
    };
}
unsafe extern "C" fn uriParseOwnUserInfoW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    loop {
        if first >= afterLast {
            uriStopSyntaxW(state, afterLast, memory);
            return ::core::ptr::null::<wchar_t>();
        }
        match *first {
            37 | 33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 59 | 61 | 65 | 66 | 67 | 68
            | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104 | 72 | 105 | 73
            | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79 | 112 | 80
            | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86 | 119 | 87
            | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56
            | 57 | 45 | 46 | 95 | 126 => {
                let afterPctSubUnres: *const wchar_t = uriParsePctSubUnresW(
                    state,
                    first,
                    afterLast,
                    memory,
                ) as *const wchar_t;
                if php_zend_type_core::ptr_is_absent(afterPctSubUnres.is_null()) {
                    return ::core::ptr::null::<wchar_t>();
                }
                first = afterPctSubUnres;
            }
            58 => {
                first = first.offset(1 as ::core::ffi::c_int as isize);
            }
            64 => {
                (*(*state).uri).userInfo.afterLast = first;
                (*(*state).uri).hostText.first = first
                    .offset(1 as ::core::ffi::c_int as isize);
                return uriParseOwnHostW(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterLast,
                    memory,
                );
            }
            _ => {
                uriStopSyntaxW(state, first, memory);
                return ::core::ptr::null::<wchar_t>();
            }
        }
    };
}
#[inline]
unsafe extern "C" fn uriOnExitPartHelperTwoW(mut state: *mut UriParserStateW) {
    (*(*state).uri).absolutePath = URI_TRUE as UriBool;
}
#[inline]
unsafe extern "C" fn uriParsePartHelperTwoW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    if first >= afterLast {
        uriOnExitPartHelperTwoW(state);
        return afterLast;
    }
    match *first {
        47 => {
            let afterAuthority: *const wchar_t = uriParseAuthorityW(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            ) as *const wchar_t;
            let mut afterPathAbsEmpty: *const wchar_t = ::core::ptr::null::<wchar_t>();
            if php_zend_type_core::ptr_is_absent(afterAuthority.is_null()) {
                return ::core::ptr::null::<wchar_t>();
            }
            afterPathAbsEmpty = uriParsePathAbsEmptyW(
                state,
                afterAuthority,
                afterLast,
                memory,
            );
            uriFixEmptyTrailSegmentW((*state).uri, memory);
            return afterPathAbsEmpty;
        }
        _ => {
            uriOnExitPartHelperTwoW(state);
            return uriParsePathAbsNoLeadSlashW(state, first, afterLast, memory);
        }
    };
}
unsafe extern "C" fn uriParsePathAbsEmptyW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    loop {
        if first >= afterLast {
            return afterLast;
        }
        match *first {
            47 => {}
            _ => {
                break;
            }
        }
        let afterSegment: *const wchar_t = uriParseSegmentW(
            state,
            first.offset(1 as ::core::ffi::c_int as isize),
            afterLast,
            memory,
        ) as *const wchar_t;
        if php_zend_type_core::ptr_is_absent(afterSegment.is_null()) {
            return ::core::ptr::null::<wchar_t>();
        }
        if uriPushPathSegmentW(
            state,
            first.offset(1 as ::core::ffi::c_int as isize),
            afterSegment,
            memory,
        ) == 0
        {
            uriStopMallocW(state, memory);
            return ::core::ptr::null::<wchar_t>();
        }
        first = afterSegment;
    }
    return first;
}
#[inline]
unsafe extern "C" fn uriParsePathAbsNoLeadSlashW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    if first >= afterLast {
        return afterLast;
    }
    match *first {
        65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104
        | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79
        | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86
        | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54
        | 55 | 56 | 57 | 45 | 46 | 95 | 126 | 33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44
        | 59 | 61 | 58 | 64 | 37 => {
            let afterSegmentNz: *const wchar_t = uriParseSegmentNzW(
                state,
                first,
                afterLast,
                memory,
            ) as *const wchar_t;
            if php_zend_type_core::ptr_is_absent(afterSegmentNz.is_null()) {
                return ::core::ptr::null::<wchar_t>();
            }
            if uriPushPathSegmentW(state, first, afterSegmentNz, memory) == 0 {
                uriStopMallocW(state, memory);
                return ::core::ptr::null::<wchar_t>();
            }
            return uriParseZeroMoreSlashSegsW(state, afterSegmentNz, afterLast, memory);
        }
        _ => return first,
    };
}
#[inline]
unsafe extern "C" fn uriParsePathRootlessW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    let afterSegmentNz: *const wchar_t = uriParseSegmentNzW(
        state,
        first,
        afterLast,
        memory,
    ) as *const wchar_t;
    if php_zend_type_core::ptr_is_absent(afterSegmentNz.is_null()) {
        return ::core::ptr::null::<wchar_t>()
    } else if uriPushPathSegmentW(state, first, afterSegmentNz, memory) == 0 {
        uriStopMallocW(state, memory);
        return ::core::ptr::null::<wchar_t>();
    }
    return uriParseZeroMoreSlashSegsW(state, afterSegmentNz, afterLast, memory);
}
unsafe extern "C" fn uriParsePcharW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    if first >= afterLast {
        uriStopSyntaxW(state, afterLast, memory);
        return ::core::ptr::null::<wchar_t>();
    }
    match *first {
        37 => return uriParsePctEncodedW(state, first, afterLast, memory),
        65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104
        | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79
        | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86
        | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54
        | 55 | 56 | 57 | 45 | 46 | 95 | 126 | 33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44
        | 59 | 61 | 58 | 64 => return first.offset(1 as ::core::ffi::c_int as isize),
        _ => {
            uriStopSyntaxW(state, first, memory);
            return ::core::ptr::null::<wchar_t>();
        }
    };
}
unsafe extern "C" fn uriParsePctEncodedW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    if first >= afterLast {
        uriStopSyntaxW(state, afterLast, memory);
        return ::core::ptr::null::<wchar_t>();
    }
    if (afterLast.offset_from(first) as ::core::ffi::c_long) < 2 as ::core::ffi::c_long {
        uriStopSyntaxW(state, afterLast, memory);
        return ::core::ptr::null::<wchar_t>();
    }
    match *first.offset(1 as ::core::ffi::c_int as isize) {
        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98 | 99 | 100 | 101 | 102
        | 65 | 66 | 67 | 68 | 69 | 70 => {
            if (afterLast.offset_from(first) as ::core::ffi::c_long)
                < 3 as ::core::ffi::c_long
            {
                uriStopSyntaxW(state, afterLast, memory);
                return ::core::ptr::null::<wchar_t>();
            }
            match *first.offset(2 as ::core::ffi::c_int as isize) {
                48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98 | 99 | 100
                | 101 | 102 | 65 | 66 | 67 | 68 | 69 | 70 => {
                    return first.offset(3 as ::core::ffi::c_int as isize);
                }
                _ => {
                    uriStopSyntaxW(
                        state,
                        first.offset(2 as ::core::ffi::c_int as isize),
                        memory,
                    );
                    return ::core::ptr::null::<wchar_t>();
                }
            }
        }
        _ => {
            uriStopSyntaxW(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                memory,
            );
            return ::core::ptr::null::<wchar_t>();
        }
    };
}
unsafe extern "C" fn uriParsePctSubUnresW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    if first >= afterLast {
        uriStopSyntaxW(state, afterLast, memory);
        return ::core::ptr::null::<wchar_t>();
    }
    match *first {
        37 => return uriParsePctEncodedW(state, first, afterLast, memory),
        33 | 36 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 59 | 61 | 65 | 66 | 67 | 68 | 69
        | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104 | 72 | 105 | 73 | 106 | 74
        | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79 | 112 | 80 | 113 | 81
        | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86 | 119 | 87 | 120 | 88
        | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 45 | 46
        | 95 | 126 => return first.offset(1 as ::core::ffi::c_int as isize),
        _ => {
            uriStopSyntaxW(state, first, memory);
            return ::core::ptr::null::<wchar_t>();
        }
    };
}
unsafe extern "C" fn uriParsePortW(
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> *const wchar_t {
    loop {
        if first >= afterLast {
            return afterLast;
        }
        match *first {
            48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {}
            _ => {
                break;
            }
        }
        first = first.offset(1 as ::core::ffi::c_int as isize);
    }
    return first;
}
unsafe extern "C" fn uriParseQueryFragW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    loop {
        if first >= afterLast {
            return afterLast;
        }
        match *first {
            65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104
            | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111
            | 79 | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118
            | 86 | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52
            | 53 | 54 | 55 | 56 | 57 | 45 | 46 | 95 | 126 | 33 | 36 | 38 | 39 | 40 | 41
            | 42 | 43 | 44 | 59 | 61 | 58 | 64 | 37 => {
                let afterPchar: *const wchar_t = uriParsePcharW(
                    state,
                    first,
                    afterLast,
                    memory,
                ) as *const wchar_t;
                if php_zend_type_core::ptr_is_absent(afterPchar.is_null()) {
                    return ::core::ptr::null::<wchar_t>();
                }
                first = afterPchar;
            }
            47 | 63 => {
                first = first.offset(1 as ::core::ffi::c_int as isize);
            }
            _ => {
                break;
            }
        }
    }
    return first;
}
unsafe extern "C" fn uriParseSegmentW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    loop {
        if first >= afterLast {
            return afterLast;
        }
        match *first {
            65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104
            | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111
            | 79 | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118
            | 86 | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49 | 50 | 51 | 52
            | 53 | 54 | 55 | 56 | 57 | 45 | 46 | 95 | 126 | 33 | 36 | 38 | 39 | 40 | 41
            | 42 | 43 | 44 | 59 | 61 | 58 | 64 | 37 => {}
            _ => {
                break;
            }
        }
        let afterPchar: *const wchar_t = uriParsePcharW(state, first, afterLast, memory)
            as *const wchar_t;
        if php_zend_type_core::ptr_is_absent(afterPchar.is_null()) {
            return ::core::ptr::null::<wchar_t>();
        }
        first = afterPchar;
    }
    return first;
}
#[inline]
unsafe extern "C" fn uriParseSegmentNzW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    let afterPchar: *const wchar_t = uriParsePcharW(state, first, afterLast, memory)
        as *const wchar_t;
    if php_zend_type_core::ptr_is_absent(afterPchar.is_null()) {
        return ::core::ptr::null::<wchar_t>();
    }
    return uriParseSegmentW(state, afterPchar, afterLast, memory);
}
#[inline]
unsafe extern "C" fn uriOnExitSegmentNzNcOrScheme2W(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    if uriPushPathSegmentW(state, (*(*state).uri).scheme.first, first, memory) == 0 {
        return URI_FALSE;
    }
    (*(*state).uri).scheme.first = ::core::ptr::null::<wchar_t>();
    return URI_TRUE;
}
unsafe extern "C" fn uriParseSegmentNzNcOrScheme2W(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    loop {
        if first >= afterLast {
            if uriOnExitSegmentNzNcOrScheme2W(state, first, memory) == 0 {
                uriStopMallocW(state, memory);
                return ::core::ptr::null::<wchar_t>();
            }
            return afterLast;
        }
        match *first {
            46 | 43 | 45 | 65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102
            | 103 | 71 | 104 | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77
            | 110 | 78 | 111 | 79 | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84
            | 117 | 85 | 118 | 86 | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 | 48 | 49
            | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                first = first.offset(1 as ::core::ffi::c_int as isize);
            }
            37 => {
                let afterPctEncoded: *const wchar_t = uriParsePctEncodedW(
                    state,
                    first,
                    afterLast,
                    memory,
                ) as *const wchar_t;
                if php_zend_type_core::ptr_is_absent(afterPctEncoded.is_null()) {
                    return ::core::ptr::null::<wchar_t>();
                }
                return uriParseMustBeSegmentNzNcW(
                    state,
                    afterPctEncoded,
                    afterLast,
                    memory,
                );
            }
            33 | 36 | 38 | 40 | 41 | 42 | 44 | 59 | 64 | 95 | 126 | 61 | 39 => {
                return uriParseMustBeSegmentNzNcW(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterLast,
                    memory,
                );
            }
            47 => {
                let mut afterZeroMoreSlashSegs: *const wchar_t = ::core::ptr::null::<
                    wchar_t,
                >();
                let afterSegment: *const wchar_t = uriParseSegmentW(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterLast,
                    memory,
                ) as *const wchar_t;
                if php_zend_type_core::ptr_is_absent(afterSegment.is_null()) {
                    return ::core::ptr::null::<wchar_t>();
                }
                if uriPushPathSegmentW(
                    state,
                    (*(*state).uri).scheme.first,
                    first,
                    memory,
                ) == 0
                {
                    uriStopMallocW(state, memory);
                    return ::core::ptr::null::<wchar_t>();
                }
                (*(*state).uri).scheme.first = ::core::ptr::null::<wchar_t>();
                if uriPushPathSegmentW(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterSegment,
                    memory,
                ) == 0
                {
                    uriStopMallocW(state, memory);
                    return ::core::ptr::null::<wchar_t>();
                }
                afterZeroMoreSlashSegs = uriParseZeroMoreSlashSegsW(
                    state,
                    afterSegment,
                    afterLast,
                    memory,
                );
                if php_zend_type_core::ptr_is_absent(afterZeroMoreSlashSegs.is_null()) {
                    return ::core::ptr::null::<wchar_t>();
                }
                return uriParseUriTailW(
                    state,
                    afterZeroMoreSlashSegs,
                    afterLast,
                    memory,
                );
            }
            58 => {
                let afterHierPart: *const wchar_t = uriParseHierPartW(
                    state,
                    first.offset(1 as ::core::ffi::c_int as isize),
                    afterLast,
                    memory,
                ) as *const wchar_t;
                (*(*state).uri).scheme.afterLast = first;
                if php_zend_type_core::ptr_is_absent(afterHierPart.is_null()) {
                    return ::core::ptr::null::<wchar_t>();
                }
                return uriParseUriTailW(state, afterHierPart, afterLast, memory);
            }
            _ => {
                if uriOnExitSegmentNzNcOrScheme2W(state, first, memory) == 0 {
                    uriStopMallocW(state, memory);
                    return ::core::ptr::null::<wchar_t>();
                }
                return uriParseUriTailW(state, first, afterLast, memory);
            }
        }
    };
}
unsafe extern "C" fn uriParseUriReferenceW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    if first >= afterLast {
        return afterLast;
    }
    match *first {
        65 | 66 | 67 | 68 | 69 | 70 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 71 | 104
        | 72 | 105 | 73 | 106 | 74 | 107 | 75 | 108 | 76 | 109 | 77 | 110 | 78 | 111 | 79
        | 112 | 80 | 113 | 81 | 114 | 82 | 115 | 83 | 116 | 84 | 117 | 85 | 118 | 86
        | 119 | 87 | 120 | 88 | 121 | 89 | 122 | 90 => {
            (*(*state).uri).scheme.first = first;
            return uriParseSegmentNzNcOrScheme2W(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            );
        }
        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 33 | 36 | 38 | 39 | 40 | 41
        | 42 | 43 | 44 | 59 | 61 | 46 | 95 | 126 | 45 | 64 => {
            (*(*state).uri).scheme.first = first;
            return uriParseMustBeSegmentNzNcW(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            );
        }
        37 => {
            let afterPctEncoded: *const wchar_t = uriParsePctEncodedW(
                state,
                first,
                afterLast,
                memory,
            ) as *const wchar_t;
            if php_zend_type_core::ptr_is_absent(afterPctEncoded.is_null()) {
                return ::core::ptr::null::<wchar_t>();
            }
            (*(*state).uri).scheme.first = first;
            return uriParseMustBeSegmentNzNcW(state, afterPctEncoded, afterLast, memory);
        }
        47 => {
            let afterPartHelperTwo: *const wchar_t = uriParsePartHelperTwoW(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            ) as *const wchar_t;
            if php_zend_type_core::ptr_is_absent(afterPartHelperTwo.is_null()) {
                return ::core::ptr::null::<wchar_t>();
            }
            return uriParseUriTailW(state, afterPartHelperTwo, afterLast, memory);
        }
        _ => return uriParseUriTailW(state, first, afterLast, memory),
    };
}
#[inline]
unsafe extern "C" fn uriParseUriTailW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    if first >= afterLast {
        return afterLast;
    }
    match *first {
        35 => {
            let afterQueryFrag: *const wchar_t = uriParseQueryFragW(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            ) as *const wchar_t;
            if php_zend_type_core::ptr_is_absent(afterQueryFrag.is_null()) {
                return ::core::ptr::null::<wchar_t>();
            }
            (*(*state).uri).fragment.first = first
                .offset(1 as ::core::ffi::c_int as isize);
            (*(*state).uri).fragment.afterLast = afterQueryFrag;
            return afterQueryFrag;
        }
        63 => {
            let afterQueryFrag_0: *const wchar_t = uriParseQueryFragW(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            ) as *const wchar_t;
            if php_zend_type_core::ptr_is_absent(afterQueryFrag_0.is_null()) {
                return ::core::ptr::null::<wchar_t>();
            }
            (*(*state).uri).query.first = first.offset(1 as ::core::ffi::c_int as isize);
            (*(*state).uri).query.afterLast = afterQueryFrag_0;
            return uriParseUriTailTwoW(state, afterQueryFrag_0, afterLast, memory);
        }
        _ => return first,
    };
}
#[inline]
unsafe extern "C" fn uriParseUriTailTwoW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    if first >= afterLast {
        return afterLast;
    }
    match *first {
        35 => {
            let afterQueryFrag: *const wchar_t = uriParseQueryFragW(
                state,
                first.offset(1 as ::core::ffi::c_int as isize),
                afterLast,
                memory,
            ) as *const wchar_t;
            if php_zend_type_core::ptr_is_absent(afterQueryFrag.is_null()) {
                return ::core::ptr::null::<wchar_t>();
            }
            (*(*state).uri).fragment.first = first
                .offset(1 as ::core::ffi::c_int as isize);
            (*(*state).uri).fragment.afterLast = afterQueryFrag;
            return afterQueryFrag;
        }
        _ => return first,
    };
}
unsafe extern "C" fn uriParseZeroMoreSlashSegsW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> *const wchar_t {
    loop {
        if first >= afterLast {
            return afterLast;
        }
        match *first {
            47 => {}
            _ => {
                break;
            }
        }
        let afterSegment: *const wchar_t = uriParseSegmentW(
            state,
            first.offset(1 as ::core::ffi::c_int as isize),
            afterLast,
            memory,
        ) as *const wchar_t;
        if php_zend_type_core::ptr_is_absent(afterSegment.is_null()) {
            return ::core::ptr::null::<wchar_t>();
        }
        if uriPushPathSegmentW(
            state,
            first.offset(1 as ::core::ffi::c_int as isize),
            afterSegment,
            memory,
        ) == 0
        {
            uriStopMallocW(state, memory);
            return ::core::ptr::null::<wchar_t>();
        }
        first = afterSegment;
    }
    return first;
}
#[inline]
unsafe extern "C" fn uriResetParserStateExceptUriW(mut state: *mut UriParserStateW) {
    let uriBackup: *mut UriUriW = (*state).uri;
    memset(
        state as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<UriParserStateW>() as size_t,
    );
    (*state).uri = uriBackup;
}
#[inline]
unsafe extern "C" fn uriPushPathSegmentW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let mut segment: *mut UriPathSegmentW = (*memory)
        .calloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        1 as size_t,
        ::core::mem::size_of::<UriPathSegmentW>() as size_t,
    ) as *mut UriPathSegmentW;
    if php_zend_type_core::ptr_is_absent(segment.is_null()) {
        return URI_FALSE;
    }
    if first == afterLast {
        (*segment).text.first = uriSafeToPointToW;
        (*segment).text.afterLast = uriSafeToPointToW;
    } else {
        (*segment).text.first = first;
        (*segment).text.afterLast = afterLast;
    }
    if (*(*state).uri).pathHead.is_null() {
        (*(*state).uri).pathHead = segment;
        (*(*state).uri).pathTail = segment;
    } else {
        (*(*(*state).uri).pathTail).next = segment as *mut UriPathSegmentStructW;
        (*(*state).uri).pathTail = segment;
    }
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriParseUriExW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> ::core::ffi::c_int {
    return uriParseUriExMmW(
        state,
        first,
        afterLast,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
unsafe extern "C" fn uriParseUriExMmW(
    mut state: *mut UriParserStateW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    let mut afterUriReference: *const wchar_t = ::core::ptr::null::<wchar_t>();
    let mut uri: *mut UriUriW = ::core::ptr::null_mut::<UriUriW>();
    if php_zend_type_core::ptr_is_absent(state.is_null()) || php_zend_type_core::ptr_is_absent(first.is_null()) || php_zend_type_core::ptr_is_absent(afterLast.is_null()) {
        return URI_ERROR_NULL;
    }
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    uri = (*state).uri;
    uriResetParserStateExceptUriW(state);
    uriResetUriW(uri);
    afterUriReference = uriParseUriReferenceW(state, first, afterLast, memory);
    if php_zend_type_core::ptr_is_absent(afterUriReference.is_null()) {
        if php_zend_type_core::ptr_is_present((*state).errorPos.is_null()) && (*state).errorPos > afterLast {
            (*state).errorPos = afterLast;
        }
        return (*state).errorCode;
    }
    if afterUriReference != afterLast {
        if afterUriReference < afterLast {
            uriStopSyntaxW(state, afterUriReference, memory);
        } else {
            uriStopSyntaxW(state, afterLast, memory);
        }
        return (*state).errorCode;
    }
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriParseUriW(
    mut state: *mut UriParserStateW,
    mut text: *const wchar_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(state.is_null()) || php_zend_type_core::ptr_is_absent(text.is_null()) {
        return URI_ERROR_NULL;
    }
    return uriParseUriExW(state, text, text.offset(wcslen(text) as isize));
}
#[no_mangle]
pub unsafe extern "C" fn uriParseSingleUriW(
    mut uri: *mut UriUriW,
    mut text: *const wchar_t,
    mut errorPos: *mut *const wchar_t,
) -> ::core::ffi::c_int {
    return uriParseSingleUriExW(uri, text, ::core::ptr::null::<wchar_t>(), errorPos);
}
#[no_mangle]
pub unsafe extern "C" fn uriParseSingleUriExW(
    mut uri: *mut UriUriW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut errorPos: *mut *const wchar_t,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(afterLast.is_null()) && php_zend_type_core::ptr_is_present(first.is_null()) {
        afterLast = first.offset(wcslen(first) as isize);
    }
    return uriParseSingleUriExMmW(
        uri,
        first,
        afterLast,
        errorPos,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriParseSingleUriExMmW(
    mut uri: *mut UriUriW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut errorPos: *mut *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    let mut state: UriParserStateW = UriParserStateStructW {
        uri: ::core::ptr::null_mut::<UriUriW>(),
        errorCode: 0,
        errorPos: ::core::ptr::null::<wchar_t>(),
        reserved: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut res: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(uri.is_null()) || php_zend_type_core::ptr_is_absent(first.is_null()) || php_zend_type_core::ptr_is_absent(afterLast.is_null()) {
        return URI_ERROR_NULL;
    }
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    state.uri = uri;
    res = uriParseUriExMmW(&raw mut state, first, afterLast, memory);
    if res != URI_SUCCESS {
        if php_zend_type_core::ptr_is_present(errorPos.is_null()) {
            *errorPos = state.errorPos;
        }
        uriFreeUriMembersMmW(uri, memory);
    }
    return res;
}
#[no_mangle]
pub unsafe extern "C" fn uriFreeUriMembersW(mut uri: *mut UriUriW) {
    uriFreeUriMembersMmW(uri, ::core::ptr::null_mut::<UriMemoryManager>());
}
#[no_mangle]
pub unsafe extern "C" fn uriFreeUriMembersMmW(
    mut uri: *mut UriUriW,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(uri.is_null()) {
        return URI_ERROR_NULL;
    }
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    if php_zend_type_core::value_is_nonzero((*uri).owner) {
        if php_zend_type_core::ptr_is_present((*uri).scheme.first.is_null()) {
            if (*uri).scheme.first != (*uri).scheme.afterLast {
                (*memory)
                    .free
                    .expect(
                        "non-null function pointer",
                    )(
                    memory as *mut UriMemoryManagerStruct,
                    (*uri).scheme.first as *mut wchar_t as *mut ::core::ffi::c_void,
                );
            }
            (*uri).scheme.first = ::core::ptr::null::<wchar_t>();
            (*uri).scheme.afterLast = ::core::ptr::null::<wchar_t>();
        }
        if php_zend_type_core::ptr_is_present((*uri).userInfo.first.is_null()) {
            if (*uri).userInfo.first != (*uri).userInfo.afterLast {
                (*memory)
                    .free
                    .expect(
                        "non-null function pointer",
                    )(
                    memory as *mut UriMemoryManagerStruct,
                    (*uri).userInfo.first as *mut wchar_t as *mut ::core::ffi::c_void,
                );
            }
            (*uri).userInfo.first = ::core::ptr::null::<wchar_t>();
            (*uri).userInfo.afterLast = ::core::ptr::null::<wchar_t>();
        }
        if php_zend_type_core::ptr_is_present((*uri).hostData.ipFuture.first.is_null()) {
            (*uri).hostText.first = ::core::ptr::null::<wchar_t>();
            (*uri).hostText.afterLast = ::core::ptr::null::<wchar_t>();
            if (*uri).hostData.ipFuture.first != (*uri).hostData.ipFuture.afterLast {
                (*memory)
                    .free
                    .expect(
                        "non-null function pointer",
                    )(
                    memory as *mut UriMemoryManagerStruct,
                    (*uri).hostData.ipFuture.first as *mut wchar_t
                        as *mut ::core::ffi::c_void,
                );
            }
            (*uri).hostData.ipFuture.first = ::core::ptr::null::<wchar_t>();
            (*uri).hostData.ipFuture.afterLast = ::core::ptr::null::<wchar_t>();
        }
        if php_zend_type_core::ptr_is_present((*uri).hostText.first.is_null()) {
            if (*uri).hostText.first != (*uri).hostText.afterLast {
                (*memory)
                    .free
                    .expect(
                        "non-null function pointer",
                    )(
                    memory as *mut UriMemoryManagerStruct,
                    (*uri).hostText.first as *mut wchar_t as *mut ::core::ffi::c_void,
                );
            }
            (*uri).hostText.first = ::core::ptr::null::<wchar_t>();
            (*uri).hostText.afterLast = ::core::ptr::null::<wchar_t>();
        }
    }
    if php_zend_type_core::ptr_is_present((*uri).hostData.ip4.is_null()) {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*uri).hostData.ip4 as *mut ::core::ffi::c_void,
        );
        (*uri).hostData.ip4 = ::core::ptr::null_mut::<UriIp4>();
    }
    if php_zend_type_core::ptr_is_present((*uri).hostData.ip6.is_null()) {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*uri).hostData.ip6 as *mut ::core::ffi::c_void,
        );
        (*uri).hostData.ip6 = ::core::ptr::null_mut::<UriIp6>();
    }
    if php_zend_type_core::value_is_nonzero((*uri).owner) && php_zend_type_core::ptr_is_present((*uri).portText.first.is_null()) {
        if (*uri).portText.first != (*uri).portText.afterLast {
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                (*uri).portText.first as *mut wchar_t as *mut ::core::ffi::c_void,
            );
        }
        (*uri).portText.first = ::core::ptr::null::<wchar_t>();
        (*uri).portText.afterLast = ::core::ptr::null::<wchar_t>();
    }
    uriFreeUriPathW(uri, memory);
    if php_zend_type_core::value_is_nonzero((*uri).owner) {
        if php_zend_type_core::ptr_is_present((*uri).query.first.is_null()) {
            if (*uri).query.first != (*uri).query.afterLast {
                (*memory)
                    .free
                    .expect(
                        "non-null function pointer",
                    )(
                    memory as *mut UriMemoryManagerStruct,
                    (*uri).query.first as *mut wchar_t as *mut ::core::ffi::c_void,
                );
            }
            (*uri).query.first = ::core::ptr::null::<wchar_t>();
            (*uri).query.afterLast = ::core::ptr::null::<wchar_t>();
        }
        if php_zend_type_core::ptr_is_present((*uri).fragment.first.is_null()) {
            if (*uri).fragment.first != (*uri).fragment.afterLast {
                (*memory)
                    .free
                    .expect(
                        "non-null function pointer",
                    )(
                    memory as *mut UriMemoryManagerStruct,
                    (*uri).fragment.first as *mut wchar_t as *mut ::core::ffi::c_void,
                );
            }
            (*uri).fragment.first = ::core::ptr::null::<wchar_t>();
            (*uri).fragment.afterLast = ::core::ptr::null::<wchar_t>();
        }
    }
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uri_TESTING_ONLY_ParseIpSixW(
    mut text: *const wchar_t,
) -> UriBool {
    let memory: *mut UriMemoryManager = &raw mut defaultMemoryManager;
    let mut uri: UriUriW = UriUriStructW {
        scheme: UriTextRangeStructW {
            first: ::core::ptr::null::<wchar_t>(),
            afterLast: ::core::ptr::null::<wchar_t>(),
        },
        userInfo: UriTextRangeStructW {
            first: ::core::ptr::null::<wchar_t>(),
            afterLast: ::core::ptr::null::<wchar_t>(),
        },
        hostText: UriTextRangeStructW {
            first: ::core::ptr::null::<wchar_t>(),
            afterLast: ::core::ptr::null::<wchar_t>(),
        },
        hostData: UriHostDataStructW {
            ip4: ::core::ptr::null_mut::<UriIp4>(),
            ip6: ::core::ptr::null_mut::<UriIp6>(),
            ipFuture: UriTextRangeStructW {
                first: ::core::ptr::null::<wchar_t>(),
                afterLast: ::core::ptr::null::<wchar_t>(),
            },
        },
        portText: UriTextRangeStructW {
            first: ::core::ptr::null::<wchar_t>(),
            afterLast: ::core::ptr::null::<wchar_t>(),
        },
        pathHead: ::core::ptr::null_mut::<UriPathSegmentW>(),
        pathTail: ::core::ptr::null_mut::<UriPathSegmentW>(),
        query: UriTextRangeStructW {
            first: ::core::ptr::null::<wchar_t>(),
            afterLast: ::core::ptr::null::<wchar_t>(),
        },
        fragment: UriTextRangeStructW {
            first: ::core::ptr::null::<wchar_t>(),
            afterLast: ::core::ptr::null::<wchar_t>(),
        },
        absolutePath: 0,
        owner: 0,
        reserved: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut parser: UriParserStateW = UriParserStateStructW {
        uri: ::core::ptr::null_mut::<UriUriW>(),
        errorCode: 0,
        errorPos: ::core::ptr::null::<wchar_t>(),
        reserved: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let afterIpSix: *const wchar_t = text.offset(wcslen(text) as isize);
    let mut res: *const wchar_t = ::core::ptr::null::<wchar_t>();
    uriResetUriW(&raw mut uri);
    parser.uri = &raw mut uri;
    uriResetParserStateExceptUriW(&raw mut parser);
    (*parser.uri).hostData.ip6 = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        (1 as size_t).wrapping_mul(::core::mem::size_of::<UriIp6>() as size_t),
    ) as *mut UriIp6;
    res = uriParseIPv6address2W(&raw mut parser, text, afterIpSix, memory);
    uriFreeUriMembersMmW(&raw mut uri, memory);
    return if res == afterIpSix { URI_TRUE } else { URI_FALSE };
}
#[no_mangle]
pub unsafe extern "C" fn uri_TESTING_ONLY_ParseIpFourW(
    mut text: *const wchar_t,
) -> UriBool {
    let mut octets: [::core::ffi::c_uchar; 4] = [0; 4];
    let mut res: ::core::ffi::c_int = uriParseIpFourAddressW(
        &raw mut octets as *mut ::core::ffi::c_uchar,
        text,
        text.offset(wcslen(text) as isize),
    );
    return if res == URI_SUCCESS { URI_TRUE } else { URI_FALSE };
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
