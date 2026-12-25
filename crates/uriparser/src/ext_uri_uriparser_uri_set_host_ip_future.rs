extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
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
    static mut defaultMemoryManager: UriMemoryManager;
    fn uriMemoryManagerIsComplete(memory: *const UriMemoryManager) -> UriBool;
    fn uriInternalSetHostMmA(
        uri: *mut UriUriA,
        hostType: UriHostType,
        first: *const ::core::ffi::c_char,
        afterLast: *const ::core::ffi::c_char,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriInternalSetHostMmW(
        uri: *mut UriUriW,
        hostType: UriHostType,
        first: *const wchar_t,
        afterLast: *const wchar_t,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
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
pub type UriHostType = UriHostTypeEnum;
pub type UriHostTypeEnum = ::core::ffi::c_uint;
pub const URI_HOST_TYPE_REGNAME: UriHostTypeEnum = 3;
pub const URI_HOST_TYPE_IPFUTURE: UriHostTypeEnum = 2;
pub const URI_HOST_TYPE_IP6: UriHostTypeEnum = 1;
pub const URI_HOST_TYPE_IP4: UriHostTypeEnum = 0;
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
pub const URI_SUCCESS: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const URI_ERROR_SYNTAX: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const URI_ERROR_NULL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const URI_ERROR_MALLOC: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const URI_ERROR_MEMORY_MANAGER_INCOMPLETE: ::core::ffi::c_int = 10
    as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn uriIsWellFormedHostIpFutureMmA(
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(first.is_null()) || php_zend_type_core::ptr_is_absent(afterLast.is_null()) {
        return URI_ERROR_NULL;
    }
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    if first < afterLast {
        match *first.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int {
            118 | 86 => {}
            _ => return URI_ERROR_SYNTAX,
        }
    }
    let inputLenChars: size_t = afterLast.offset_from(first) as ::core::ffi::c_long
        as size_t;
    let MAX_SIZE_T: size_t = -(1 as ::core::ffi::c_int) as size_t;
    if MAX_SIZE_T.wrapping_sub(inputLenChars)
        < (3 as ::core::ffi::c_int + 1 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            as size_t
    {
        return URI_ERROR_MALLOC;
    }
    let candidateLenChars: size_t = (3 as size_t)
        .wrapping_add(inputLenChars)
        .wrapping_add(1 as size_t);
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
        b"//[\0" as *const u8 as *const ::core::ffi::c_char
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
    memcpy(
        candidate.offset(3 as ::core::ffi::c_int as isize).offset(inputLenChars as isize)
            as *mut ::core::ffi::c_void,
        b"]\0" as *const u8 as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        (2 as size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
    );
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
    let res: ::core::ffi::c_int = uriParseSingleUriExMmA(
        &raw mut uri,
        candidate,
        candidate.offset(candidateLenChars as isize),
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
        memory,
    ) as ::core::ffi::c_int;
    if res == URI_SUCCESS {
        uriFreeUriMembersMmA(&raw mut uri, memory);
    }
    (*memory)
        .free
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, candidate as *mut ::core::ffi::c_void);
    return res;
}
#[no_mangle]
pub unsafe extern "C" fn uriIsWellFormedHostIpFutureA(
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return uriIsWellFormedHostIpFutureMmA(
        first,
        afterLast,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriSetHostIpFutureMmA(
    mut uri: *mut UriUriA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    return uriInternalSetHostMmA(uri, URI_HOST_TYPE_IPFUTURE, first, afterLast, memory);
}
#[no_mangle]
pub unsafe extern "C" fn uriSetHostIpFutureA(
    mut uri: *mut UriUriA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return uriSetHostIpFutureMmA(
        uri,
        first,
        afterLast,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriIsWellFormedHostIpFutureMmW(
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(first.is_null()) || php_zend_type_core::ptr_is_absent(afterLast.is_null()) {
        return URI_ERROR_NULL;
    }
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    if first < afterLast {
        match *first.offset(0 as ::core::ffi::c_int as isize) {
            118 | 86 => {}
            _ => return URI_ERROR_SYNTAX,
        }
    }
    let inputLenChars: size_t = afterLast.offset_from(first) as ::core::ffi::c_long
        as size_t;
    let MAX_SIZE_T: size_t = -(1 as ::core::ffi::c_int) as size_t;
    if MAX_SIZE_T.wrapping_sub(inputLenChars)
        < (3 as ::core::ffi::c_int + 1 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            as size_t
    {
        return URI_ERROR_MALLOC;
    }
    let candidateLenChars: size_t = (3 as size_t)
        .wrapping_add(inputLenChars)
        .wrapping_add(1 as size_t);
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
        (b"/\0\0\0/\0\0\0[\0\0\0\0\0\0\0" as *const u8 as *const [u8; 16]) as *const ::core::ffi::c_int
            as *const ::core::ffi::c_void,
        (3 as size_t).wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
    );
    memcpy(
        candidate.offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
        first as *const ::core::ffi::c_void,
        inputLenChars.wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
    );
    memcpy(
        candidate.offset(3 as ::core::ffi::c_int as isize).offset(inputLenChars as isize)
            as *mut ::core::ffi::c_void,
        (b"]\0\0\0\0\0\0\0" as *const u8 as *const [u8; 8]) as *const ::core::ffi::c_int
            as *const ::core::ffi::c_void,
        (2 as size_t).wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
    );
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
    let res: ::core::ffi::c_int = uriParseSingleUriExMmW(
        &raw mut uri,
        candidate,
        candidate.offset(candidateLenChars as isize),
        ::core::ptr::null_mut::<*const wchar_t>(),
        memory,
    ) as ::core::ffi::c_int;
    if res == URI_SUCCESS {
        uriFreeUriMembersMmW(&raw mut uri, memory);
    }
    (*memory)
        .free
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, candidate as *mut ::core::ffi::c_void);
    return res;
}
#[no_mangle]
pub unsafe extern "C" fn uriIsWellFormedHostIpFutureW(
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> ::core::ffi::c_int {
    return uriIsWellFormedHostIpFutureMmW(
        first,
        afterLast,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriSetHostIpFutureMmW(
    mut uri: *mut UriUriW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    return uriInternalSetHostMmW(uri, URI_HOST_TYPE_IPFUTURE, first, afterLast, memory);
}
#[no_mangle]
pub unsafe extern "C" fn uriSetHostIpFutureW(
    mut uri: *mut UriUriW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> ::core::ffi::c_int {
    return uriSetHostIpFutureMmW(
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
