extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn uriHasHostA(uri: *const UriUriA) -> UriBool;
    fn uriParseSingleUriExMmA(
        uri: *mut UriUriA,
        first: *const ::core::ffi::c_char,
        afterLast: *const ::core::ffi::c_char,
        errorPos: *mut *const ::core::ffi::c_char,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriFreeUriMembersMmA(
        uri: *mut UriUriA,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriMakeOwnerMmA(
        uri: *mut UriUriA,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriHasHostW(uri: *const UriUriW) -> UriBool;
    fn uriParseSingleUriExMmW(
        uri: *mut UriUriW,
        first: *const wchar_t,
        afterLast: *const wchar_t,
        errorPos: *mut *const wchar_t,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriFreeUriMembersMmW(
        uri: *mut UriUriW,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriMakeOwnerMmW(
        uri: *mut UriUriW,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriFreeUriPathA(
        uri: *mut UriUriA,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriFixPathNoSchemeA(uri: *mut UriUriA, memory: *mut UriMemoryManager) -> UriBool;
    fn uriEnsureThatPathIsNotMistakenForHostA(
        uri: *mut UriUriA,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    fn uriFreeUriPathW(
        uri: *mut UriUriW,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriFixPathNoSchemeW(uri: *mut UriUriW, memory: *mut UriMemoryManager) -> UriBool;
    fn uriEnsureThatPathIsNotMistakenForHostW(
        uri: *mut UriUriW,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    static mut defaultMemoryManager: UriMemoryManager;
    fn uriMemoryManagerIsComplete(memory: *const UriMemoryManager) -> UriBool;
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
pub const URI_TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const URI_FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URI_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URI_ERROR_SYNTAX: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const URI_ERROR_NULL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const URI_ERROR_MALLOC: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const URI_ERROR_MEMORY_MANAGER_INCOMPLETE: ::core::ffi::c_int = 10
    as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn uriIsWellFormedPathA(
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut hasHost: UriBool,
) -> UriBool {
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
                if (afterLast.offset_from(first) as ::core::ffi::c_long)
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
unsafe extern "C" fn uriDropEmptyFirstPathSegmentA(
    mut uri: *mut UriUriA,
    mut memory: *mut UriMemoryManager,
) {
    let originalHead: *mut UriPathSegmentA = (*uri).pathHead;
    (*uri).pathHead = (*(*uri).pathHead).next as *mut UriPathSegmentA;
    (*originalHead).text.first = ::core::ptr::null::<::core::ffi::c_char>();
    (*originalHead).text.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
    (*memory)
        .free
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        originalHead as *mut ::core::ffi::c_void,
    );
}
unsafe extern "C" fn uriTransformEmptyLeadPathSegmentsA(
    mut uri: *mut UriUriA,
    mut memory: *mut UriMemoryManager,
) {
    if uriHasHostA(uri) == URI_TRUE || php_zend_type_core::ptr_is_absent((*uri).pathHead.is_null())
        || (*(*uri).pathHead).text.first != (*(*uri).pathHead).text.afterLast
    {
        return;
    }
    uriDropEmptyFirstPathSegmentA(uri, memory);
    (*uri).absolutePath = URI_TRUE as UriBool;
}
unsafe extern "C" fn uriInternalSetPathA(
    mut destUri: *mut UriUriA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if uriHasHostA(destUri) == URI_TRUE {
        first = first.offset(1);
    } else if first == afterLast {
        return URI_SUCCESS
    }
    let inputLenChars: size_t = afterLast.offset_from(first) as ::core::ffi::c_long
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
#[no_mangle]
pub unsafe extern "C" fn uriSetPathMmA(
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
        memory = &raw mut defaultMemoryManager;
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
    (*uri).absolutePath = URI_FALSE as UriBool;
    if php_zend_type_core::ptr_is_absent(first.is_null()) {
        return URI_SUCCESS;
    }
    if (*uri).owner == URI_FALSE {
        res = uriMakeOwnerMmA(uri, memory);
        if res != URI_SUCCESS {
            return res;
        }
    }
    res = uriInternalSetPathA(uri, first, afterLast, memory);
    return res;
}
#[no_mangle]
pub unsafe extern "C" fn uriSetPathA(
    mut uri: *mut UriUriA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return uriSetPathMmA(
        uri,
        first,
        afterLast,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriIsWellFormedPathW(
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut hasHost: UriBool,
) -> UriBool {
    if php_zend_type_core::ptr_is_absent(first.is_null()) || php_zend_type_core::ptr_is_absent(afterLast.is_null()) {
        return URI_FALSE;
    }
    if hasHost == URI_TRUE
        && (first >= afterLast
            || *first.offset(0 as ::core::ffi::c_int as isize) != '/' as i32)
    {
        return URI_FALSE;
    }
    while first < afterLast {
        match *first.offset(0 as ::core::ffi::c_int as isize) {
            37 => {
                if (afterLast.offset_from(first) as ::core::ffi::c_long)
                    < 3 as ::core::ffi::c_long
                {
                    return URI_FALSE;
                }
                match *first.offset(1 as ::core::ffi::c_int as isize) {
                    48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98 | 99 | 100
                    | 101 | 102 | 65 | 66 | 67 | 68 | 69 | 70 => {}
                    _ => return URI_FALSE,
                }
                match *first.offset(2 as ::core::ffi::c_int as isize) {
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
unsafe extern "C" fn uriDropEmptyFirstPathSegmentW(
    mut uri: *mut UriUriW,
    mut memory: *mut UriMemoryManager,
) {
    let originalHead: *mut UriPathSegmentW = (*uri).pathHead;
    (*uri).pathHead = (*(*uri).pathHead).next as *mut UriPathSegmentW;
    (*originalHead).text.first = ::core::ptr::null::<wchar_t>();
    (*originalHead).text.afterLast = ::core::ptr::null::<wchar_t>();
    (*memory)
        .free
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        originalHead as *mut ::core::ffi::c_void,
    );
}
unsafe extern "C" fn uriTransformEmptyLeadPathSegmentsW(
    mut uri: *mut UriUriW,
    mut memory: *mut UriMemoryManager,
) {
    if uriHasHostW(uri) == URI_TRUE || php_zend_type_core::ptr_is_absent((*uri).pathHead.is_null())
        || (*(*uri).pathHead).text.first != (*(*uri).pathHead).text.afterLast
    {
        return;
    }
    uriDropEmptyFirstPathSegmentW(uri, memory);
    (*uri).absolutePath = URI_TRUE as UriBool;
}
unsafe extern "C" fn uriInternalSetPathW(
    mut destUri: *mut UriUriW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if uriHasHostW(destUri) == URI_TRUE {
        first = first.offset(1);
    } else if first == afterLast {
        return URI_SUCCESS
    }
    let inputLenChars: size_t = afterLast.offset_from(first) as ::core::ffi::c_long
        as size_t;
    let MAX_SIZE_T: size_t = -(1 as ::core::ffi::c_int) as size_t;
    if MAX_SIZE_T.wrapping_sub(inputLenChars)
        < (3 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t
    {
        return URI_ERROR_MALLOC;
    }
    let candidateLenChars: size_t = (3 as size_t).wrapping_add(inputLenChars);
    if MAX_SIZE_T.wrapping_div(::core::mem::size_of::<wchar_t>() as size_t)
        < candidateLenChars.wrapping_add(1 as size_t)
    {
        return URI_ERROR_MALLOC;
    }
    let candidate: *mut wchar_t = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        candidateLenChars
            .wrapping_add(1 as size_t)
            .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
    ) as *mut wchar_t;
    if php_zend_type_core::ptr_is_absent(candidate.is_null()) {
        return URI_ERROR_MALLOC;
    }
    memcpy(
        candidate as *mut ::core::ffi::c_void,
        (b"/\0\0\0/\0\0\0/\0\0\0\0\0\0\0" as *const u8 as *const [u8; 16]) as *const ::core::ffi::c_int
            as *const ::core::ffi::c_void,
        (3 as size_t).wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
    );
    memcpy(
        candidate.offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        first as *const ::core::ffi::c_void,
        inputLenChars.wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
    );
    *candidate.offset((3 as size_t).wrapping_add(inputLenChars) as isize) = '\0' as i32
        as wchar_t;
    let mut tempUri: UriUriW = UriUriStructW {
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
    let mut res: ::core::ffi::c_int = uriParseSingleUriExMmW(
        &raw mut tempUri,
        candidate,
        candidate.offset(candidateLenChars as isize),
        ::core::ptr::null_mut::<*const wchar_t>(),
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
    res = uriMakeOwnerMmW(&raw mut tempUri, memory);
    if res != URI_SUCCESS {
        uriFreeUriMembersMmW(&raw mut tempUri, memory);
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
    tempUri.pathHead = ::core::ptr::null_mut::<UriPathSegmentW>();
    tempUri.pathTail = ::core::ptr::null_mut::<UriPathSegmentW>();
    uriFreeUriMembersMmW(&raw mut tempUri, memory);
    (*memory)
        .free
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, candidate as *mut ::core::ffi::c_void);
    uriTransformEmptyLeadPathSegmentsW(destUri, memory);
    let mut success: UriBool = uriFixPathNoSchemeW(destUri, memory);
    if success == URI_FALSE {
        return URI_ERROR_MALLOC;
    }
    success = uriEnsureThatPathIsNotMistakenForHostW(destUri, memory);
    if success == URI_FALSE {
        return URI_ERROR_MALLOC;
    }
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriSetPathMmW(
    mut uri: *mut UriUriW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(uri.is_null())
        || (first == NULL_0 as *const wchar_t) as ::core::ffi::c_int
            != (afterLast == NULL_0 as *const wchar_t) as ::core::ffi::c_int
    {
        return URI_ERROR_NULL;
    }
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    if php_zend_type_core::ptr_is_present(first.is_null())
        && uriIsWellFormedPathW(first, afterLast, uriHasHostW(uri)) == URI_FALSE
    {
        return URI_ERROR_SYNTAX;
    }
    let mut res: ::core::ffi::c_int = uriFreeUriPathW(uri, memory);
    if res != URI_SUCCESS {
        return res;
    }
    (*uri).absolutePath = URI_FALSE as UriBool;
    if php_zend_type_core::ptr_is_absent(first.is_null()) {
        return URI_SUCCESS;
    }
    if (*uri).owner == URI_FALSE {
        res = uriMakeOwnerMmW(uri, memory);
        if res != URI_SUCCESS {
            return res;
        }
    }
    res = uriInternalSetPathW(uri, first, afterLast, memory);
    return res;
}
#[no_mangle]
pub unsafe extern "C" fn uriSetPathW(
    mut uri: *mut UriUriW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> ::core::ffi::c_int {
    return uriSetPathMmW(
        uri,
        first,
        afterLast,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
