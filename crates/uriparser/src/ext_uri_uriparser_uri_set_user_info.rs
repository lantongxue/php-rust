extern "C" {
    fn uriHasHostA(uri: *const UriUriA) -> UriBool;
    fn uriMakeOwnerMmA(
        uri: *mut UriUriA,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriHasHostW(uri: *const UriUriW) -> UriBool;
    fn uriMakeOwnerMmW(
        uri: *mut UriUriW,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriCopyRangeAsNeededA(
        destRange: *mut UriTextRangeA,
        sourceRange: *const UriTextRangeA,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    fn uriCopyRangeAsNeededW(
        destRange: *mut UriTextRangeW,
        sourceRange: *const UriTextRangeW,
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
pub const URI_ERROR_SETUSERINFO_HOST_NOT_SET: ::core::ffi::c_int = 12
    as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn uriIsWellFormedUserInfoA(
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> UriBool {
    if php_zend_type_core::ptr_is_absent(first.is_null()) || php_zend_type_core::ptr_is_absent(afterLast.is_null()) {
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
            | 42 | 43 | 44 | 59 | 61 | 58 => {}
            _ => return URI_FALSE,
        }
        first = first.offset(1);
    }
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriSetUserInfoMmA(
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
    if php_zend_type_core::ptr_is_present(first.is_null()) && uriHasHostA(uri) == URI_FALSE {
        return URI_ERROR_SETUSERINFO_HOST_NOT_SET;
    }
    if php_zend_type_core::ptr_is_present(first.is_null()) && uriIsWellFormedUserInfoA(first, afterLast) == URI_FALSE {
        return URI_ERROR_SYNTAX;
    }
    if (*uri).owner == URI_TRUE && (*uri).userInfo.first != (*uri).userInfo.afterLast {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*uri).userInfo.first as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        );
    }
    (*uri).userInfo.first = ::core::ptr::null::<::core::ffi::c_char>();
    (*uri).userInfo.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
    if php_zend_type_core::ptr_is_absent(first.is_null()) {
        return URI_SUCCESS;
    }
    if (*uri).owner == URI_FALSE {
        let res: ::core::ffi::c_int = uriMakeOwnerMmA(uri, memory) as ::core::ffi::c_int;
        if res != URI_SUCCESS {
            return res;
        }
    }
    let mut sourceRange: UriTextRangeA = UriTextRangeStructA {
        first: ::core::ptr::null::<::core::ffi::c_char>(),
        afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    sourceRange.first = first;
    sourceRange.afterLast = afterLast;
    if uriCopyRangeAsNeededA(&raw mut (*uri).userInfo, &raw mut sourceRange, memory)
        == URI_FALSE
    {
        return URI_ERROR_MALLOC;
    }
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriSetUserInfoA(
    mut uri: *mut UriUriA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return uriSetUserInfoMmA(
        uri,
        first,
        afterLast,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriIsWellFormedUserInfoW(
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> UriBool {
    if php_zend_type_core::ptr_is_absent(first.is_null()) || php_zend_type_core::ptr_is_absent(afterLast.is_null()) {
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
            | 42 | 43 | 44 | 59 | 61 | 58 => {}
            _ => return URI_FALSE,
        }
        first = first.offset(1);
    }
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriSetUserInfoMmW(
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
    if php_zend_type_core::ptr_is_present(first.is_null()) && uriHasHostW(uri) == URI_FALSE {
        return URI_ERROR_SETUSERINFO_HOST_NOT_SET;
    }
    if php_zend_type_core::ptr_is_present(first.is_null()) && uriIsWellFormedUserInfoW(first, afterLast) == URI_FALSE {
        return URI_ERROR_SYNTAX;
    }
    if (*uri).owner == URI_TRUE && (*uri).userInfo.first != (*uri).userInfo.afterLast {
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
    if php_zend_type_core::ptr_is_absent(first.is_null()) {
        return URI_SUCCESS;
    }
    if (*uri).owner == URI_FALSE {
        let res: ::core::ffi::c_int = uriMakeOwnerMmW(uri, memory) as ::core::ffi::c_int;
        if res != URI_SUCCESS {
            return res;
        }
    }
    let mut sourceRange: UriTextRangeW = UriTextRangeStructW {
        first: ::core::ptr::null::<wchar_t>(),
        afterLast: ::core::ptr::null::<wchar_t>(),
    };
    sourceRange.first = first;
    sourceRange.afterLast = afterLast;
    if uriCopyRangeAsNeededW(&raw mut (*uri).userInfo, &raw mut sourceRange, memory)
        == URI_FALSE
    {
        return URI_ERROR_MALLOC;
    }
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriSetUserInfoW(
    mut uri: *mut UriUriW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> ::core::ffi::c_int {
    return uriSetUserInfoMmW(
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
