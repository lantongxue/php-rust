extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn uriIsUnreserved(code: ::core::ffi::c_int) -> UriBool;
    fn uriCopyRangeA(
        destRange: *mut UriTextRangeA,
        sourceRange: *const UriTextRangeA,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    fn uriRemoveDotSegmentsExA(
        uri: *mut UriUriA,
        relative: UriBool,
        pathOwned: UriBool,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    fn uriHexdigToIntA(hexdig: ::core::ffi::c_char) -> ::core::ffi::c_uchar;
    fn uriHexToLetterExA(
        value: ::core::ffi::c_uint,
        uppercase: UriBool,
    ) -> ::core::ffi::c_char;
    fn uriFixEmptyTrailSegmentA(uri: *mut UriUriA, memory: *mut UriMemoryManager);
    fn uriCopyRangeW(
        destRange: *mut UriTextRangeW,
        sourceRange: *const UriTextRangeW,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    fn uriRemoveDotSegmentsExW(
        uri: *mut UriUriW,
        relative: UriBool,
        pathOwned: UriBool,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    fn uriHexdigToIntW(hexdig: wchar_t) -> ::core::ffi::c_uchar;
    fn uriHexToLetterExW(value: ::core::ffi::c_uint, uppercase: UriBool) -> wchar_t;
    fn uriFixEmptyTrailSegmentW(uri: *mut UriUriW, memory: *mut UriMemoryManager);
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
pub type UriNormalizationMaskEnum = ::core::ffi::c_uint;
pub const URI_NORMALIZE_PORT: UriNormalizationMaskEnum = 64;
pub const URI_NORMALIZE_FRAGMENT: UriNormalizationMaskEnum = 32;
pub const URI_NORMALIZE_QUERY: UriNormalizationMaskEnum = 16;
pub const URI_NORMALIZE_PATH: UriNormalizationMaskEnum = 8;
pub const URI_NORMALIZE_HOST: UriNormalizationMaskEnum = 4;
pub const URI_NORMALIZE_USER_INFO: UriNormalizationMaskEnum = 2;
pub const URI_NORMALIZE_SCHEME: UriNormalizationMaskEnum = 1;
pub const URI_NORMALIZED: UriNormalizationMaskEnum = 0;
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
pub const URI_ERROR_NULL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const URI_ERROR_MALLOC: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const URI_ERROR_MEMORY_MANAGER_INCOMPLETE: ::core::ffi::c_int = 10
    as ::core::ffi::c_int;
pub const SIZE_MAX: usize = usize::MAX;
#[no_mangle]
pub unsafe extern "C" fn uriPreventLeakageA(
    mut uri: *mut UriUriA,
    mut revertMask: ::core::ffi::c_uint,
    mut memory: *mut UriMemoryManager,
) {
    if revertMask & URI_NORMALIZE_SCHEME as ::core::ffi::c_int as ::core::ffi::c_uint
        != 0
    {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*uri).scheme.first as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        );
        (*uri).scheme.first = ::core::ptr::null::<::core::ffi::c_char>();
        (*uri).scheme.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
    }
    if revertMask & URI_NORMALIZE_USER_INFO as ::core::ffi::c_int as ::core::ffi::c_uint
        != 0
    {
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
    if revertMask & URI_NORMALIZE_HOST as ::core::ffi::c_int as ::core::ffi::c_uint != 0
    {
        if php_zend_type_core::ptr_is_present((*uri).hostData.ipFuture.first.is_null()) {
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                (*uri).hostData.ipFuture.first as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
            );
            (*uri).hostData.ipFuture.first = ::core::ptr::null::<::core::ffi::c_char>();
            (*uri).hostData.ipFuture.afterLast = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
            (*uri).hostText.first = ::core::ptr::null::<::core::ffi::c_char>();
            (*uri).hostText.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
        } else if php_zend_type_core::ptr_is_present((*uri).hostText.first.is_null()) {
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
    if revertMask & URI_NORMALIZE_PATH as ::core::ffi::c_int as ::core::ffi::c_uint != 0
    {
        let mut walker: *mut UriPathSegmentA = (*uri).pathHead;
        while php_zend_type_core::ptr_is_present(walker.is_null()) {
            let next: *mut UriPathSegmentA = (*walker).next as *mut UriPathSegmentA;
            if (*walker).text.afterLast > (*walker).text.first {
                (*memory)
                    .free
                    .expect(
                        "non-null function pointer",
                    )(
                    memory as *mut UriMemoryManagerStruct,
                    (*walker).text.first as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                );
            }
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                walker as *mut ::core::ffi::c_void,
            );
            walker = next;
        }
        (*uri).pathHead = ::core::ptr::null_mut::<UriPathSegmentA>();
        (*uri).pathTail = ::core::ptr::null_mut::<UriPathSegmentA>();
    }
    if revertMask & URI_NORMALIZE_QUERY as ::core::ffi::c_int as ::core::ffi::c_uint != 0
    {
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
    if revertMask & URI_NORMALIZE_FRAGMENT as ::core::ffi::c_int as ::core::ffi::c_uint
        != 0
    {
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
#[inline]
unsafe extern "C" fn uriContainsUppercaseLettersA(
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> UriBool {
    if php_zend_type_core::ptr_is_present(first.is_null()) && php_zend_type_core::ptr_is_present(afterLast.is_null()) && afterLast > first {
        let mut i: *const ::core::ffi::c_char = first;
        while i < afterLast {
            if *i as ::core::ffi::c_int >= 'A' as i32
                && *i as ::core::ffi::c_int <= 'Z' as i32
            {
                return URI_TRUE;
            }
            i = i.offset(1);
        }
    }
    return URI_FALSE;
}
#[inline]
unsafe extern "C" fn uriContainsUglyPercentEncodingA(
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> UriBool {
    if php_zend_type_core::ptr_is_present(first.is_null()) && php_zend_type_core::ptr_is_present(afterLast.is_null()) && afterLast > first {
        let mut i: *const ::core::ffi::c_char = first;
        while i.offset(2 as ::core::ffi::c_int as isize) < afterLast {
            if *i.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                == '%' as i32
            {
                if *i.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    >= 'a' as i32
                    && *i.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        <= 'f' as i32
                    || *i.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        >= 'a' as i32
                        && *i.offset(2 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int <= 'f' as i32
                {
                    return URI_TRUE
                } else {
                    let left: ::core::ffi::c_uchar = uriHexdigToIntA(
                        *i.offset(1 as ::core::ffi::c_int as isize),
                    ) as ::core::ffi::c_uchar;
                    let right: ::core::ffi::c_uchar = uriHexdigToIntA(
                        *i.offset(2 as ::core::ffi::c_int as isize),
                    ) as ::core::ffi::c_uchar;
                    let code: ::core::ffi::c_int = 16 as ::core::ffi::c_int
                        * left as ::core::ffi::c_int + right as ::core::ffi::c_int;
                    if uriIsUnreserved(code) != 0 {
                        return URI_TRUE;
                    }
                }
            }
            i = i.offset(1);
        }
    }
    return URI_FALSE;
}
#[inline]
unsafe extern "C" fn uriLowercaseInplaceA(
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) {
    if php_zend_type_core::ptr_is_present(first.is_null()) && php_zend_type_core::ptr_is_present(afterLast.is_null()) && afterLast > first {
        let mut i: *mut ::core::ffi::c_char = first as *mut ::core::ffi::c_char;
        let lowerUpperDiff: ::core::ffi::c_int = 'a' as i32 - 'A' as i32;
        while i < afterLast as *mut ::core::ffi::c_char {
            if *i as ::core::ffi::c_int >= 'A' as i32
                && *i as ::core::ffi::c_int <= 'Z' as i32
            {
                *i = (*i as ::core::ffi::c_int + lowerUpperDiff) as ::core::ffi::c_char;
            }
            i = i.offset(1);
        }
    }
}
#[inline]
unsafe extern "C" fn uriLowercaseInplaceExceptPercentEncodingA(
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) {
    if php_zend_type_core::ptr_is_present(first.is_null()) && php_zend_type_core::ptr_is_present(afterLast.is_null()) && afterLast > first {
        let mut i: *mut ::core::ffi::c_char = first as *mut ::core::ffi::c_char;
        let lowerUpperDiff: ::core::ffi::c_int = 'a' as i32 - 'A' as i32;
        while i < afterLast as *mut ::core::ffi::c_char {
            if *i as ::core::ffi::c_int >= 'A' as i32
                && *i as ::core::ffi::c_int <= 'Z' as i32
            {
                *i = (*i as ::core::ffi::c_int + lowerUpperDiff) as ::core::ffi::c_char;
            } else if *i as ::core::ffi::c_int == '%' as i32 {
                if i.offset(3 as ::core::ffi::c_int as isize)
                    >= afterLast as *mut ::core::ffi::c_char
                {
                    return;
                }
                i = i.offset(2 as ::core::ffi::c_int as isize);
            }
            i = i.offset(1);
        }
    }
}
#[inline]
unsafe extern "C" fn uriLowercaseMallocA(
    mut first: *mut *const ::core::ffi::c_char,
    mut afterLast: *mut *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let lowerUpperDiff: ::core::ffi::c_int = 'a' as i32 - 'A' as i32;
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut i: size_t = 0 as size_t;
    if php_zend_type_core::ptr_is_absent(first.is_null()) || php_zend_type_core::ptr_is_absent(afterLast.is_null()) || php_zend_type_core::ptr_is_absent((*first).is_null())
        || php_zend_type_core::ptr_is_absent((*afterLast).is_null())
    {
        return URI_FALSE;
    }
    let lenInChars: size_t = (*afterLast).offset_from(*first) as ::core::ffi::c_long
        as size_t;
    if php_zend_type_core::value_is_zero(lenInChars) {
        return URI_TRUE;
    }
    if lenInChars
        > (SIZE_MAX as usize)
            .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
    {
        return URI_FALSE;
    }
    buffer = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        lenInChars.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
    ) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(buffer.is_null()) {
        return URI_FALSE;
    }
    while i < lenInChars {
        if *(*first).offset(i as isize) as ::core::ffi::c_int >= 'A' as i32
            && *(*first).offset(i as isize) as ::core::ffi::c_int <= 'Z' as i32
        {
            *buffer.offset(i as isize) = (*(*first).offset(i as isize)
                as ::core::ffi::c_int + lowerUpperDiff) as ::core::ffi::c_char;
        } else {
            *buffer.offset(i as isize) = *(*first).offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    *first = buffer;
    *afterLast = buffer.offset(lenInChars as isize);
    return URI_TRUE;
}
#[inline]
unsafe extern "C" fn uriFixPercentEncodingEngineA(
    mut inFirst: *const ::core::ffi::c_char,
    mut inAfterLast: *const ::core::ffi::c_char,
    mut outFirst: *const ::core::ffi::c_char,
    mut outAfterLast: *mut *const ::core::ffi::c_char,
) {
    let mut write: *mut ::core::ffi::c_char = outFirst as *mut ::core::ffi::c_char;
    let lenInChars: size_t = inAfterLast.offset_from(inFirst) as ::core::ffi::c_long
        as size_t;
    let mut i: size_t = 0 as size_t;
    while i.wrapping_add(2 as size_t) < lenInChars {
        if *inFirst.offset(i as isize) as ::core::ffi::c_int != '%' as i32 {
            *write.offset(0 as ::core::ffi::c_int as isize) = *inFirst
                .offset(i as isize);
            write = write.offset(1);
        } else {
            let one: ::core::ffi::c_char = *inFirst
                .offset(i.wrapping_add(1 as size_t) as isize);
            let two: ::core::ffi::c_char = *inFirst
                .offset(i.wrapping_add(2 as size_t) as isize);
            let left: ::core::ffi::c_uchar = uriHexdigToIntA(one)
                as ::core::ffi::c_uchar;
            let right: ::core::ffi::c_uchar = uriHexdigToIntA(two)
                as ::core::ffi::c_uchar;
            let code: ::core::ffi::c_int = 16 as ::core::ffi::c_int
                * left as ::core::ffi::c_int + right as ::core::ffi::c_int;
            if uriIsUnreserved(code) != 0 {
                *write.offset(0 as ::core::ffi::c_int as isize) = code
                    as ::core::ffi::c_char;
                write = write.offset(1);
            } else {
                *write.offset(0 as ::core::ffi::c_int as isize) = '%' as i32
                    as ::core::ffi::c_char;
                *write.offset(1 as ::core::ffi::c_int as isize) = uriHexToLetterExA(
                    left as ::core::ffi::c_uint,
                    URI_TRUE,
                );
                *write.offset(2 as ::core::ffi::c_int as isize) = uriHexToLetterExA(
                    right as ::core::ffi::c_uint,
                    URI_TRUE,
                );
                write = write.offset(3 as ::core::ffi::c_int as isize);
            }
            i = i.wrapping_add(2 as size_t);
        }
        i = i.wrapping_add(1);
    }
    while i < lenInChars {
        *write.offset(0 as ::core::ffi::c_int as isize) = *inFirst.offset(i as isize);
        write = write.offset(1);
        i = i.wrapping_add(1);
    }
    *outAfterLast = write;
}
#[inline]
unsafe extern "C" fn uriFixPercentEncodingInplaceA(
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *mut *const ::core::ffi::c_char,
) {
    if php_zend_type_core::ptr_is_absent(first.is_null()) || php_zend_type_core::ptr_is_absent(afterLast.is_null()) || php_zend_type_core::ptr_is_absent((*afterLast).is_null()) {
        return;
    }
    uriFixPercentEncodingEngineA(first, *afterLast, first, afterLast);
}
#[inline]
unsafe extern "C" fn uriFixPercentEncodingMallocA(
    mut first: *mut *const ::core::ffi::c_char,
    mut afterLast: *mut *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let mut buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if php_zend_type_core::ptr_is_absent(first.is_null()) || php_zend_type_core::ptr_is_absent(afterLast.is_null()) || php_zend_type_core::ptr_is_absent((*first).is_null())
        || php_zend_type_core::ptr_is_absent((*afterLast).is_null())
    {
        return URI_FALSE;
    }
    let lenInChars: size_t = (*afterLast).offset_from(*first) as ::core::ffi::c_long
        as size_t;
    if php_zend_type_core::value_is_zero(lenInChars) {
        return URI_TRUE;
    }
    if lenInChars
        > (SIZE_MAX as usize)
            .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
    {
        return URI_FALSE;
    }
    buffer = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        lenInChars.wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
    ) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(buffer.is_null()) {
        return URI_FALSE;
    }
    uriFixPercentEncodingEngineA(*first, *afterLast, buffer, afterLast);
    *first = buffer;
    return URI_TRUE;
}
#[inline]
unsafe extern "C" fn uriMakeRangeOwnerA(
    mut revertMask: *mut ::core::ffi::c_uint,
    mut maskTest: ::core::ffi::c_uint,
    mut range: *mut UriTextRangeA,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    if *revertMask & maskTest == 0 as ::core::ffi::c_uint && php_zend_type_core::ptr_is_present((*range).first.is_null())
        && php_zend_type_core::ptr_is_present((*range).afterLast.is_null()) && (*range).afterLast > (*range).first
    {
        if uriCopyRangeA(range, range, memory) == URI_FALSE {
            return URI_FALSE;
        }
        *revertMask |= maskTest;
    }
    return URI_TRUE;
}
#[inline]
unsafe extern "C" fn uriMakeOwnerEngineA(
    mut uri: *mut UriUriA,
    mut revertMask: *mut ::core::ffi::c_uint,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let mut walker: *mut UriPathSegmentA = (*uri).pathHead;
    if uriMakeRangeOwnerA(
        revertMask,
        URI_NORMALIZE_SCHEME as ::core::ffi::c_int as ::core::ffi::c_uint,
        &raw mut (*uri).scheme,
        memory,
    ) == 0
        || uriMakeRangeOwnerA(
            revertMask,
            URI_NORMALIZE_USER_INFO as ::core::ffi::c_int as ::core::ffi::c_uint,
            &raw mut (*uri).userInfo,
            memory,
        ) == 0
        || uriMakeRangeOwnerA(
            revertMask,
            URI_NORMALIZE_QUERY as ::core::ffi::c_int as ::core::ffi::c_uint,
            &raw mut (*uri).query,
            memory,
        ) == 0
        || uriMakeRangeOwnerA(
            revertMask,
            URI_NORMALIZE_FRAGMENT as ::core::ffi::c_int as ::core::ffi::c_uint,
            &raw mut (*uri).fragment,
            memory,
        ) == 0
    {
        return URI_FALSE;
    }
    if *revertMask & URI_NORMALIZE_HOST as ::core::ffi::c_int as ::core::ffi::c_uint
        == 0 as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present((*uri).hostData.ipFuture.first.is_null()) {
            if uriMakeRangeOwnerA(
                revertMask,
                URI_NORMALIZE_HOST as ::core::ffi::c_int as ::core::ffi::c_uint,
                &raw mut (*uri).hostData.ipFuture,
                memory,
            ) == 0
            {
                return URI_FALSE;
            }
            (*uri).hostText.first = (*uri).hostData.ipFuture.first;
            (*uri).hostText.afterLast = (*uri).hostData.ipFuture.afterLast;
        } else if php_zend_type_core::ptr_is_present((*uri).hostText.first.is_null()) {
            if uriMakeRangeOwnerA(
                revertMask,
                URI_NORMALIZE_HOST as ::core::ffi::c_int as ::core::ffi::c_uint,
                &raw mut (*uri).hostText,
                memory,
            ) == 0
            {
                return URI_FALSE;
            }
        }
    }
    if *revertMask & URI_NORMALIZE_PATH as ::core::ffi::c_int as ::core::ffi::c_uint
        == 0 as ::core::ffi::c_uint
    {
        while php_zend_type_core::ptr_is_present(walker.is_null()) {
            if uriMakeRangeOwnerA(
                revertMask,
                0 as ::core::ffi::c_uint,
                &raw mut (*walker).text,
                memory,
            ) == 0
            {
                let mut ranger: *mut UriPathSegmentA = (*uri).pathHead;
                while ranger != walker {
                    let next: *mut UriPathSegmentA = (*ranger).next
                        as *mut UriPathSegmentA;
                    if php_zend_type_core::ptr_is_present((*ranger).text.first.is_null())
                        && php_zend_type_core::ptr_is_present((*ranger).text.afterLast.is_null())
                        && (*ranger).text.afterLast > (*ranger).text.first
                    {
                        (*memory)
                            .free
                            .expect(
                                "non-null function pointer",
                            )(
                            memory as *mut UriMemoryManagerStruct,
                            (*ranger).text.first as *mut ::core::ffi::c_char
                                as *mut ::core::ffi::c_void,
                        );
                    }
                    (*memory)
                        .free
                        .expect(
                            "non-null function pointer",
                        )(
                        memory as *mut UriMemoryManagerStruct,
                        ranger as *mut ::core::ffi::c_void,
                    );
                    ranger = next;
                }
                while php_zend_type_core::ptr_is_present(walker.is_null()) {
                    let next_0: *mut UriPathSegmentA = (*walker).next
                        as *mut UriPathSegmentA;
                    (*memory)
                        .free
                        .expect(
                            "non-null function pointer",
                        )(
                        memory as *mut UriMemoryManagerStruct,
                        walker as *mut ::core::ffi::c_void,
                    );
                    walker = next_0;
                }
                (*uri).pathHead = ::core::ptr::null_mut::<UriPathSegmentA>();
                (*uri).pathTail = ::core::ptr::null_mut::<UriPathSegmentA>();
                return URI_FALSE;
            }
            walker = (*walker).next as *mut UriPathSegmentA;
        }
        *revertMask |= URI_NORMALIZE_PATH as ::core::ffi::c_int as ::core::ffi::c_uint;
    }
    if uriMakeRangeOwnerA(
        revertMask,
        0 as ::core::ffi::c_uint,
        &raw mut (*uri).portText,
        memory,
    ) == 0
    {
        return URI_FALSE;
    }
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriNormalizeSyntaxMaskRequiredA(
    mut uri: *const UriUriA,
) -> ::core::ffi::c_uint {
    let mut outMask: ::core::ffi::c_uint = URI_NORMALIZED as ::core::ffi::c_int
        as ::core::ffi::c_uint;
    uriNormalizeSyntaxMaskRequiredExA(uri, &raw mut outMask);
    return outMask;
}
#[no_mangle]
pub unsafe extern "C" fn uriNormalizeSyntaxMaskRequiredExA(
    mut uri: *const UriUriA,
    mut outMask: *mut ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let memory: *mut UriMemoryManager = ::core::ptr::null_mut::<UriMemoryManager>();
    let mut writeableClone: UriUriA = UriUriStructA {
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
    if php_zend_type_core::ptr_is_absent(uri.is_null()) || php_zend_type_core::ptr_is_absent(outMask.is_null()) {
        return URI_ERROR_NULL;
    }
    memcpy(
        &raw mut writeableClone as *mut ::core::ffi::c_void,
        uri as *const ::core::ffi::c_void,
        (1 as size_t).wrapping_mul(::core::mem::size_of::<UriUriA>() as size_t),
    );
    uriNormalizeSyntaxEngineA(
        &raw mut writeableClone,
        0 as ::core::ffi::c_uint,
        outMask,
        memory,
    );
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriNormalizeSyntaxExA(
    mut uri: *mut UriUriA,
    mut mask: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    return uriNormalizeSyntaxExMmA(
        uri,
        mask,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriNormalizeSyntaxExMmA(
    mut uri: *mut UriUriA,
    mut mask: ::core::ffi::c_uint,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    return uriNormalizeSyntaxEngineA(
        uri,
        mask,
        ::core::ptr::null_mut::<::core::ffi::c_uint>(),
        memory,
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriNormalizeSyntaxA(
    mut uri: *mut UriUriA,
) -> ::core::ffi::c_int {
    return uriNormalizeSyntaxExA(uri, -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint);
}
unsafe extern "C" fn uriPastLeadingZerosA(
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut remainderFirst: *const ::core::ffi::c_char = first;
    while remainderFirst < afterLast
        && *remainderFirst.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '0' as i32
    {
        remainderFirst = remainderFirst.offset(1);
    }
    if remainderFirst == afterLast {
        remainderFirst = remainderFirst.offset(-1);
    }
    return remainderFirst;
}
unsafe extern "C" fn uriDropLeadingZerosInplaceA(
    mut first: *mut ::core::ffi::c_char,
    mut afterLast: *mut *const ::core::ffi::c_char,
) {
    if first == *afterLast as *mut ::core::ffi::c_char {
        return;
    }
    let remainderFirst: *const ::core::ffi::c_char = uriPastLeadingZerosA(
        first,
        *afterLast,
    ) as *const ::core::ffi::c_char;
    if remainderFirst > first as *const ::core::ffi::c_char {
        let remainderLen: size_t = (*afterLast).offset_from(remainderFirst)
            as ::core::ffi::c_long as size_t;
        memmove(
            first as *mut ::core::ffi::c_void,
            remainderFirst as *const ::core::ffi::c_void,
            remainderLen
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t),
        );
        *first.offset(remainderLen as isize) = '\0' as i32 as ::core::ffi::c_char;
        *afterLast = first.offset(remainderLen as isize);
    }
}
unsafe extern "C" fn uriAdvancePastLeadingZerosA(
    mut first: *mut *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) {
    if *first == afterLast {
        return;
    }
    let remainderFirst: *const ::core::ffi::c_char = uriPastLeadingZerosA(
        *first,
        afterLast,
    ) as *const ::core::ffi::c_char;
    *first = remainderFirst;
}
#[inline]
unsafe extern "C" fn uriNormalizeSyntaxEngineA(
    mut uri: *mut UriUriA,
    mut inMask: ::core::ffi::c_uint,
    mut outMask: *mut ::core::ffi::c_uint,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    let mut revertMask: ::core::ffi::c_uint = URI_NORMALIZED as ::core::ffi::c_int
        as ::core::ffi::c_uint;
    php_zend_type_core::ptr_is_absent(outMask.is_null());
    if php_zend_type_core::ptr_is_absent(uri.is_null()) {
        if php_zend_type_core::ptr_is_present(outMask.is_null()) {
            *outMask = URI_NORMALIZED as ::core::ffi::c_int as ::core::ffi::c_uint;
            return URI_SUCCESS;
        } else {
            return URI_ERROR_NULL
        }
    }
    if php_zend_type_core::ptr_is_present(outMask.is_null()) {
        *outMask = URI_NORMALIZED as ::core::ffi::c_int as ::core::ffi::c_uint;
    } else if inMask == URI_NORMALIZED as ::core::ffi::c_int as ::core::ffi::c_uint {
        return URI_SUCCESS
    }
    if php_zend_type_core::ptr_is_present(outMask.is_null()) {
        let normalizeScheme: UriBool = uriContainsUppercaseLettersA(
            (*uri).scheme.first,
            (*uri).scheme.afterLast,
        ) as UriBool;
        let normalizeHostCase: UriBool = uriContainsUppercaseLettersA(
            (*uri).hostText.first,
            (*uri).hostText.afterLast,
        ) as UriBool;
        if php_zend_type_core::value_is_nonzero(normalizeScheme) {
            *outMask
                |= URI_NORMALIZE_SCHEME as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        if php_zend_type_core::value_is_nonzero(normalizeHostCase) {
            *outMask |= URI_NORMALIZE_HOST as ::core::ffi::c_int as ::core::ffi::c_uint;
        } else {
            let normalizeHostPrecent: UriBool = uriContainsUglyPercentEncodingA(
                (*uri).hostText.first,
                (*uri).hostText.afterLast,
            ) as UriBool;
            if php_zend_type_core::value_is_nonzero(normalizeHostPrecent) {
                *outMask
                    |= URI_NORMALIZE_HOST as ::core::ffi::c_int as ::core::ffi::c_uint;
            }
        }
    } else {
        if inMask & URI_NORMALIZE_SCHEME as ::core::ffi::c_int as ::core::ffi::c_uint
            != 0 && php_zend_type_core::ptr_is_present((*uri).scheme.first.is_null())
        {
            if php_zend_type_core::value_is_nonzero((*uri).owner) {
                uriLowercaseInplaceA((*uri).scheme.first, (*uri).scheme.afterLast);
            } else {
                if uriLowercaseMallocA(
                    &raw mut (*uri).scheme.first,
                    &raw mut (*uri).scheme.afterLast,
                    memory,
                ) == 0
                {
                    uriPreventLeakageA(uri, revertMask, memory);
                    return URI_ERROR_MALLOC;
                }
                revertMask
                    |= URI_NORMALIZE_SCHEME as ::core::ffi::c_int as ::core::ffi::c_uint;
            }
        }
        if inMask & URI_NORMALIZE_HOST as ::core::ffi::c_int as ::core::ffi::c_uint != 0
        {
            if php_zend_type_core::ptr_is_present((*uri).hostData.ipFuture.first.is_null()) {
                if php_zend_type_core::value_is_nonzero((*uri).owner) {
                    uriLowercaseInplaceA(
                        (*uri).hostData.ipFuture.first,
                        (*uri).hostData.ipFuture.afterLast,
                    );
                } else {
                    if uriLowercaseMallocA(
                        &raw mut (*uri).hostData.ipFuture.first,
                        &raw mut (*uri).hostData.ipFuture.afterLast,
                        memory,
                    ) == 0
                    {
                        uriPreventLeakageA(uri, revertMask, memory);
                        return URI_ERROR_MALLOC;
                    }
                    revertMask
                        |= URI_NORMALIZE_HOST as ::core::ffi::c_int
                            as ::core::ffi::c_uint;
                }
                (*uri).hostText.first = (*uri).hostData.ipFuture.first;
                (*uri).hostText.afterLast = (*uri).hostData.ipFuture.afterLast;
            } else if php_zend_type_core::ptr_is_present((*uri).hostText.first.is_null()) && php_zend_type_core::ptr_is_absent((*uri).hostData.ip4.is_null()) {
                if php_zend_type_core::value_is_nonzero((*uri).owner) {
                    uriFixPercentEncodingInplaceA(
                        (*uri).hostText.first,
                        &raw mut (*uri).hostText.afterLast,
                    );
                } else {
                    if uriFixPercentEncodingMallocA(
                        &raw mut (*uri).hostText.first,
                        &raw mut (*uri).hostText.afterLast,
                        memory,
                    ) == 0
                    {
                        uriPreventLeakageA(uri, revertMask, memory);
                        return URI_ERROR_MALLOC;
                    }
                    revertMask
                        |= URI_NORMALIZE_HOST as ::core::ffi::c_int
                            as ::core::ffi::c_uint;
                }
                uriLowercaseInplaceExceptPercentEncodingA(
                    (*uri).hostText.first,
                    (*uri).hostText.afterLast,
                );
            }
        }
    }
    if php_zend_type_core::ptr_is_present(outMask.is_null()) {
        if php_zend_type_core::ptr_is_present((*uri).portText.first.is_null()) {
            let portLen: size_t = (*uri)
                .portText
                .afterLast
                .offset_from((*uri).portText.first) as ::core::ffi::c_long as size_t;
            if portLen > 1 as size_t
                && *(*uri).portText.first.offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int == '0' as i32
            {
                *outMask
                    |= URI_NORMALIZE_PORT as ::core::ffi::c_int as ::core::ffi::c_uint;
            }
        }
    } else if inMask & URI_NORMALIZE_PORT as ::core::ffi::c_int as ::core::ffi::c_uint
        != 0 && php_zend_type_core::ptr_is_present((*uri).portText.first.is_null())
    {
        if php_zend_type_core::value_is_nonzero((*uri).owner) {
            uriDropLeadingZerosInplaceA(
                (*uri).portText.first as *mut ::core::ffi::c_char,
                &raw mut (*uri).portText.afterLast,
            );
        } else {
            uriAdvancePastLeadingZerosA(
                &raw mut (*uri).portText.first,
                (*uri).portText.afterLast,
            );
        }
    }
    if php_zend_type_core::ptr_is_present(outMask.is_null()) {
        let normalizeUserInfo: UriBool = uriContainsUglyPercentEncodingA(
            (*uri).userInfo.first,
            (*uri).userInfo.afterLast,
        ) as UriBool;
        if php_zend_type_core::value_is_nonzero(normalizeUserInfo) {
            *outMask
                |= URI_NORMALIZE_USER_INFO as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
    } else if inMask
        & URI_NORMALIZE_USER_INFO as ::core::ffi::c_int as ::core::ffi::c_uint != 0
        && php_zend_type_core::ptr_is_present((*uri).userInfo.first.is_null())
    {
        if php_zend_type_core::value_is_nonzero((*uri).owner) {
            uriFixPercentEncodingInplaceA(
                (*uri).userInfo.first,
                &raw mut (*uri).userInfo.afterLast,
            );
        } else {
            if uriFixPercentEncodingMallocA(
                &raw mut (*uri).userInfo.first,
                &raw mut (*uri).userInfo.afterLast,
                memory,
            ) == 0
            {
                uriPreventLeakageA(uri, revertMask, memory);
                return URI_ERROR_MALLOC;
            }
            revertMask
                |= URI_NORMALIZE_USER_INFO as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
    }
    if php_zend_type_core::ptr_is_present(outMask.is_null()) {
        let mut walker: *const UriPathSegmentA = (*uri).pathHead;
        while php_zend_type_core::ptr_is_present(walker.is_null()) {
            let first: *const ::core::ffi::c_char = (*walker).text.first;
            let afterLast: *const ::core::ffi::c_char = (*walker).text.afterLast;
            if php_zend_type_core::ptr_is_present(first.is_null()) && php_zend_type_core::ptr_is_present(afterLast.is_null()) && afterLast > first
                && (afterLast.offset_from(first) as ::core::ffi::c_long
                    == 1 as ::core::ffi::c_long
                    && *first.offset(0 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int == '.' as i32
                    || afterLast.offset_from(first) as ::core::ffi::c_long
                        == 2 as ::core::ffi::c_long
                        && *first.offset(0 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int == '.' as i32
                        && *first.offset(1 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int == '.' as i32
                    || uriContainsUglyPercentEncodingA(first, afterLast) != 0)
            {
                *outMask
                    |= URI_NORMALIZE_PATH as ::core::ffi::c_int as ::core::ffi::c_uint;
                break;
            } else {
                walker = (*walker).next;
            }
        }
    } else if inMask & URI_NORMALIZE_PATH as ::core::ffi::c_int as ::core::ffi::c_uint
        != 0
    {
        let mut walker_0: *mut UriPathSegmentA = ::core::ptr::null_mut::<
            UriPathSegmentA,
        >();
        let relative: UriBool = if php_zend_type_core::ptr_is_absent((*uri).scheme.first.is_null())
            && php_zend_type_core::value_is_zero((*uri).absolutePath)
        {
            URI_TRUE
        } else {
            URI_FALSE
        };
        walker_0 = (*uri).pathHead;
        if php_zend_type_core::value_is_nonzero((*uri).owner) {
            while php_zend_type_core::ptr_is_present(walker_0.is_null()) {
                uriFixPercentEncodingInplaceA(
                    (*walker_0).text.first,
                    &raw mut (*walker_0).text.afterLast,
                );
                walker_0 = (*walker_0).next as *mut UriPathSegmentA;
            }
        } else {
            while php_zend_type_core::ptr_is_present(walker_0.is_null()) {
                if uriFixPercentEncodingMallocA(
                    &raw mut (*walker_0).text.first,
                    &raw mut (*walker_0).text.afterLast,
                    memory,
                ) == 0
                {
                    uriPreventLeakageA(uri, revertMask, memory);
                    return URI_ERROR_MALLOC;
                }
                walker_0 = (*walker_0).next as *mut UriPathSegmentA;
            }
            revertMask
                |= URI_NORMALIZE_PATH as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        if uriRemoveDotSegmentsExA(
            uri,
            relative,
            ((*uri).owner == URI_TRUE
                || revertMask
                    & URI_NORMALIZE_PATH as ::core::ffi::c_int as ::core::ffi::c_uint
                    != 0 as ::core::ffi::c_uint) as ::core::ffi::c_int,
            memory,
        ) == 0
        {
            uriPreventLeakageA(uri, revertMask, memory);
            return URI_ERROR_MALLOC;
        }
        uriFixEmptyTrailSegmentA(uri, memory);
    }
    if php_zend_type_core::ptr_is_present(outMask.is_null()) {
        let normalizeQuery: UriBool = uriContainsUglyPercentEncodingA(
            (*uri).query.first,
            (*uri).query.afterLast,
        ) as UriBool;
        let normalizeFragment: UriBool = uriContainsUglyPercentEncodingA(
            (*uri).fragment.first,
            (*uri).fragment.afterLast,
        ) as UriBool;
        if php_zend_type_core::value_is_nonzero(normalizeQuery) {
            *outMask |= URI_NORMALIZE_QUERY as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        if php_zend_type_core::value_is_nonzero(normalizeFragment) {
            *outMask
                |= URI_NORMALIZE_FRAGMENT as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
    } else {
        if inMask & URI_NORMALIZE_QUERY as ::core::ffi::c_int as ::core::ffi::c_uint != 0
            && php_zend_type_core::ptr_is_present((*uri).query.first.is_null())
        {
            if php_zend_type_core::value_is_nonzero((*uri).owner) {
                uriFixPercentEncodingInplaceA(
                    (*uri).query.first,
                    &raw mut (*uri).query.afterLast,
                );
            } else {
                if uriFixPercentEncodingMallocA(
                    &raw mut (*uri).query.first,
                    &raw mut (*uri).query.afterLast,
                    memory,
                ) == 0
                {
                    uriPreventLeakageA(uri, revertMask, memory);
                    return URI_ERROR_MALLOC;
                }
                revertMask
                    |= URI_NORMALIZE_QUERY as ::core::ffi::c_int as ::core::ffi::c_uint;
            }
        }
        if inMask & URI_NORMALIZE_FRAGMENT as ::core::ffi::c_int as ::core::ffi::c_uint
            != 0 && php_zend_type_core::ptr_is_present((*uri).fragment.first.is_null())
        {
            if php_zend_type_core::value_is_nonzero((*uri).owner) {
                uriFixPercentEncodingInplaceA(
                    (*uri).fragment.first,
                    &raw mut (*uri).fragment.afterLast,
                );
            } else {
                if uriFixPercentEncodingMallocA(
                    &raw mut (*uri).fragment.first,
                    &raw mut (*uri).fragment.afterLast,
                    memory,
                ) == 0
                {
                    uriPreventLeakageA(uri, revertMask, memory);
                    return URI_ERROR_MALLOC;
                }
                revertMask
                    |= URI_NORMALIZE_FRAGMENT as ::core::ffi::c_int
                        as ::core::ffi::c_uint;
            }
        }
    }
    if php_zend_type_core::ptr_is_absent(outMask.is_null()) && php_zend_type_core::value_is_zero((*uri).owner) {
        if uriMakeOwnerEngineA(uri, &raw mut revertMask, memory) == 0 {
            uriPreventLeakageA(uri, revertMask, memory);
            return URI_ERROR_MALLOC;
        }
        (*uri).owner = URI_TRUE as UriBool;
    }
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriMakeOwnerMmA(
    mut uri: *mut UriUriA,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    let mut revertMask: ::core::ffi::c_uint = URI_NORMALIZED as ::core::ffi::c_int
        as ::core::ffi::c_uint;
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    if php_zend_type_core::ptr_is_absent(uri.is_null()) {
        return URI_ERROR_NULL;
    }
    if (*uri).owner == URI_TRUE {
        return URI_SUCCESS;
    }
    if uriMakeOwnerEngineA(uri, &raw mut revertMask, memory) == 0 {
        uriPreventLeakageA(uri, revertMask, memory);
        return URI_ERROR_MALLOC;
    }
    (*uri).owner = URI_TRUE as UriBool;
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriMakeOwnerA(mut uri: *mut UriUriA) -> ::core::ffi::c_int {
    return uriMakeOwnerMmA(uri, ::core::ptr::null_mut::<UriMemoryManager>());
}
#[no_mangle]
pub unsafe extern "C" fn uriPreventLeakageW(
    mut uri: *mut UriUriW,
    mut revertMask: ::core::ffi::c_uint,
    mut memory: *mut UriMemoryManager,
) {
    if revertMask & URI_NORMALIZE_SCHEME as ::core::ffi::c_int as ::core::ffi::c_uint
        != 0
    {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*uri).scheme.first as *mut wchar_t as *mut ::core::ffi::c_void,
        );
        (*uri).scheme.first = ::core::ptr::null::<wchar_t>();
        (*uri).scheme.afterLast = ::core::ptr::null::<wchar_t>();
    }
    if revertMask & URI_NORMALIZE_USER_INFO as ::core::ffi::c_int as ::core::ffi::c_uint
        != 0
    {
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
    if revertMask & URI_NORMALIZE_HOST as ::core::ffi::c_int as ::core::ffi::c_uint != 0
    {
        if php_zend_type_core::ptr_is_present((*uri).hostData.ipFuture.first.is_null()) {
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                (*uri).hostData.ipFuture.first as *mut wchar_t
                    as *mut ::core::ffi::c_void,
            );
            (*uri).hostData.ipFuture.first = ::core::ptr::null::<wchar_t>();
            (*uri).hostData.ipFuture.afterLast = ::core::ptr::null::<wchar_t>();
            (*uri).hostText.first = ::core::ptr::null::<wchar_t>();
            (*uri).hostText.afterLast = ::core::ptr::null::<wchar_t>();
        } else if php_zend_type_core::ptr_is_present((*uri).hostText.first.is_null()) {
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
    if revertMask & URI_NORMALIZE_PATH as ::core::ffi::c_int as ::core::ffi::c_uint != 0
    {
        let mut walker: *mut UriPathSegmentW = (*uri).pathHead;
        while php_zend_type_core::ptr_is_present(walker.is_null()) {
            let next: *mut UriPathSegmentW = (*walker).next as *mut UriPathSegmentW;
            if (*walker).text.afterLast > (*walker).text.first {
                (*memory)
                    .free
                    .expect(
                        "non-null function pointer",
                    )(
                    memory as *mut UriMemoryManagerStruct,
                    (*walker).text.first as *mut wchar_t as *mut ::core::ffi::c_void,
                );
            }
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                walker as *mut ::core::ffi::c_void,
            );
            walker = next;
        }
        (*uri).pathHead = ::core::ptr::null_mut::<UriPathSegmentW>();
        (*uri).pathTail = ::core::ptr::null_mut::<UriPathSegmentW>();
    }
    if revertMask & URI_NORMALIZE_QUERY as ::core::ffi::c_int as ::core::ffi::c_uint != 0
    {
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
    if revertMask & URI_NORMALIZE_FRAGMENT as ::core::ffi::c_int as ::core::ffi::c_uint
        != 0
    {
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
#[inline]
unsafe extern "C" fn uriContainsUppercaseLettersW(
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> UriBool {
    if php_zend_type_core::ptr_is_present(first.is_null()) && php_zend_type_core::ptr_is_present(afterLast.is_null()) && afterLast > first {
        let mut i: *const wchar_t = first;
        while i < afterLast {
            if *i >= 'A' as i32 && *i <= 'Z' as i32 {
                return URI_TRUE;
            }
            i = i.offset(1);
        }
    }
    return URI_FALSE;
}
#[inline]
unsafe extern "C" fn uriContainsUglyPercentEncodingW(
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> UriBool {
    if php_zend_type_core::ptr_is_present(first.is_null()) && php_zend_type_core::ptr_is_present(afterLast.is_null()) && afterLast > first {
        let mut i: *const wchar_t = first;
        while i.offset(2 as ::core::ffi::c_int as isize) < afterLast {
            if *i.offset(0 as ::core::ffi::c_int as isize) == '%' as i32 {
                if *i.offset(1 as ::core::ffi::c_int as isize) >= 'a' as i32
                    && *i.offset(1 as ::core::ffi::c_int as isize) <= 'f' as i32
                    || *i.offset(2 as ::core::ffi::c_int as isize) >= 'a' as i32
                        && *i.offset(2 as ::core::ffi::c_int as isize) <= 'f' as i32
                {
                    return URI_TRUE
                } else {
                    let left: ::core::ffi::c_uchar = uriHexdigToIntW(
                        *i.offset(1 as ::core::ffi::c_int as isize),
                    ) as ::core::ffi::c_uchar;
                    let right: ::core::ffi::c_uchar = uriHexdigToIntW(
                        *i.offset(2 as ::core::ffi::c_int as isize),
                    ) as ::core::ffi::c_uchar;
                    let code: ::core::ffi::c_int = 16 as ::core::ffi::c_int
                        * left as ::core::ffi::c_int + right as ::core::ffi::c_int;
                    if uriIsUnreserved(code) != 0 {
                        return URI_TRUE;
                    }
                }
            }
            i = i.offset(1);
        }
    }
    return URI_FALSE;
}
#[inline]
unsafe extern "C" fn uriLowercaseInplaceW(
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) {
    if php_zend_type_core::ptr_is_present(first.is_null()) && php_zend_type_core::ptr_is_present(afterLast.is_null()) && afterLast > first {
        let mut i: *mut wchar_t = first as *mut wchar_t;
        let lowerUpperDiff: ::core::ffi::c_int = 'a' as i32 - 'A' as i32;
        while i < afterLast as *mut wchar_t {
            if *i >= 'A' as i32 && *i <= 'Z' as i32 {
                *i = (*i).wrapping_add(lowerUpperDiff as wchar_t);
            }
            i = i.offset(1);
        }
    }
}
#[inline]
unsafe extern "C" fn uriLowercaseInplaceExceptPercentEncodingW(
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) {
    if php_zend_type_core::ptr_is_present(first.is_null()) && php_zend_type_core::ptr_is_present(afterLast.is_null()) && afterLast > first {
        let mut i: *mut wchar_t = first as *mut wchar_t;
        let lowerUpperDiff: ::core::ffi::c_int = 'a' as i32 - 'A' as i32;
        while i < afterLast as *mut wchar_t {
            if *i >= 'A' as i32 && *i <= 'Z' as i32 {
                *i = (*i).wrapping_add(lowerUpperDiff as wchar_t);
            } else if *i == '%' as i32 {
                if i.offset(3 as ::core::ffi::c_int as isize)
                    >= afterLast as *mut wchar_t
                {
                    return;
                }
                i = i.offset(2 as ::core::ffi::c_int as isize);
            }
            i = i.offset(1);
        }
    }
}
#[inline]
unsafe extern "C" fn uriLowercaseMallocW(
    mut first: *mut *const wchar_t,
    mut afterLast: *mut *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let lowerUpperDiff: ::core::ffi::c_int = 'a' as i32 - 'A' as i32;
    let mut buffer: *mut wchar_t = ::core::ptr::null_mut::<wchar_t>();
    let mut i: size_t = 0 as size_t;
    if php_zend_type_core::ptr_is_absent(first.is_null()) || php_zend_type_core::ptr_is_absent(afterLast.is_null()) || php_zend_type_core::ptr_is_absent((*first).is_null())
        || php_zend_type_core::ptr_is_absent((*afterLast).is_null())
    {
        return URI_FALSE;
    }
    let lenInChars: size_t = (*afterLast).offset_from(*first) as ::core::ffi::c_long
        as size_t;
    if php_zend_type_core::value_is_zero(lenInChars) {
        return URI_TRUE;
    }
    if lenInChars
        > (SIZE_MAX as usize).wrapping_div(::core::mem::size_of::<wchar_t>() as usize)
    {
        return URI_FALSE;
    }
    buffer = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        lenInChars.wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
    ) as *mut wchar_t;
    if php_zend_type_core::ptr_is_absent(buffer.is_null()) {
        return URI_FALSE;
    }
    while i < lenInChars {
        if *(*first).offset(i as isize) >= 'A' as i32
            && *(*first).offset(i as isize) <= 'Z' as i32
        {
            *buffer.offset(i as isize) = (*(*first).offset(i as isize))
                .wrapping_add(lowerUpperDiff as wchar_t);
        } else {
            *buffer.offset(i as isize) = *(*first).offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    *first = buffer;
    *afterLast = buffer.offset(lenInChars as isize);
    return URI_TRUE;
}
#[inline]
unsafe extern "C" fn uriFixPercentEncodingEngineW(
    mut inFirst: *const wchar_t,
    mut inAfterLast: *const wchar_t,
    mut outFirst: *const wchar_t,
    mut outAfterLast: *mut *const wchar_t,
) {
    let mut write: *mut wchar_t = outFirst as *mut wchar_t;
    let lenInChars: size_t = inAfterLast.offset_from(inFirst) as ::core::ffi::c_long
        as size_t;
    let mut i: size_t = 0 as size_t;
    while i.wrapping_add(2 as size_t) < lenInChars {
        if *inFirst.offset(i as isize) != '%' as i32 {
            *write.offset(0 as ::core::ffi::c_int as isize) = *inFirst
                .offset(i as isize);
            write = write.offset(1);
        } else {
            let one: wchar_t = *inFirst.offset(i.wrapping_add(1 as size_t) as isize);
            let two: wchar_t = *inFirst.offset(i.wrapping_add(2 as size_t) as isize);
            let left: ::core::ffi::c_uchar = uriHexdigToIntW(one)
                as ::core::ffi::c_uchar;
            let right: ::core::ffi::c_uchar = uriHexdigToIntW(two)
                as ::core::ffi::c_uchar;
            let code: ::core::ffi::c_int = 16 as ::core::ffi::c_int
                * left as ::core::ffi::c_int + right as ::core::ffi::c_int;
            if uriIsUnreserved(code) != 0 {
                *write.offset(0 as ::core::ffi::c_int as isize) = code as wchar_t;
                write = write.offset(1);
            } else {
                *write.offset(0 as ::core::ffi::c_int as isize) = '%' as i32 as wchar_t;
                *write.offset(1 as ::core::ffi::c_int as isize) = uriHexToLetterExW(
                    left as ::core::ffi::c_uint,
                    URI_TRUE,
                );
                *write.offset(2 as ::core::ffi::c_int as isize) = uriHexToLetterExW(
                    right as ::core::ffi::c_uint,
                    URI_TRUE,
                );
                write = write.offset(3 as ::core::ffi::c_int as isize);
            }
            i = i.wrapping_add(2 as size_t);
        }
        i = i.wrapping_add(1);
    }
    while i < lenInChars {
        *write.offset(0 as ::core::ffi::c_int as isize) = *inFirst.offset(i as isize);
        write = write.offset(1);
        i = i.wrapping_add(1);
    }
    *outAfterLast = write;
}
#[inline]
unsafe extern "C" fn uriFixPercentEncodingInplaceW(
    mut first: *const wchar_t,
    mut afterLast: *mut *const wchar_t,
) {
    if php_zend_type_core::ptr_is_absent(first.is_null()) || php_zend_type_core::ptr_is_absent(afterLast.is_null()) || php_zend_type_core::ptr_is_absent((*afterLast).is_null()) {
        return;
    }
    uriFixPercentEncodingEngineW(first, *afterLast, first, afterLast);
}
#[inline]
unsafe extern "C" fn uriFixPercentEncodingMallocW(
    mut first: *mut *const wchar_t,
    mut afterLast: *mut *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let mut buffer: *mut wchar_t = ::core::ptr::null_mut::<wchar_t>();
    if php_zend_type_core::ptr_is_absent(first.is_null()) || php_zend_type_core::ptr_is_absent(afterLast.is_null()) || php_zend_type_core::ptr_is_absent((*first).is_null())
        || php_zend_type_core::ptr_is_absent((*afterLast).is_null())
    {
        return URI_FALSE;
    }
    let lenInChars: size_t = (*afterLast).offset_from(*first) as ::core::ffi::c_long
        as size_t;
    if php_zend_type_core::value_is_zero(lenInChars) {
        return URI_TRUE;
    }
    if lenInChars
        > (SIZE_MAX as usize).wrapping_div(::core::mem::size_of::<wchar_t>() as usize)
    {
        return URI_FALSE;
    }
    buffer = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        lenInChars.wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
    ) as *mut wchar_t;
    if php_zend_type_core::ptr_is_absent(buffer.is_null()) {
        return URI_FALSE;
    }
    uriFixPercentEncodingEngineW(*first, *afterLast, buffer, afterLast);
    *first = buffer;
    return URI_TRUE;
}
#[inline]
unsafe extern "C" fn uriMakeRangeOwnerW(
    mut revertMask: *mut ::core::ffi::c_uint,
    mut maskTest: ::core::ffi::c_uint,
    mut range: *mut UriTextRangeW,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    if *revertMask & maskTest == 0 as ::core::ffi::c_uint && php_zend_type_core::ptr_is_present((*range).first.is_null())
        && php_zend_type_core::ptr_is_present((*range).afterLast.is_null()) && (*range).afterLast > (*range).first
    {
        if uriCopyRangeW(range, range, memory) == URI_FALSE {
            return URI_FALSE;
        }
        *revertMask |= maskTest;
    }
    return URI_TRUE;
}
#[inline]
unsafe extern "C" fn uriMakeOwnerEngineW(
    mut uri: *mut UriUriW,
    mut revertMask: *mut ::core::ffi::c_uint,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let mut walker: *mut UriPathSegmentW = (*uri).pathHead;
    if uriMakeRangeOwnerW(
        revertMask,
        URI_NORMALIZE_SCHEME as ::core::ffi::c_int as ::core::ffi::c_uint,
        &raw mut (*uri).scheme,
        memory,
    ) == 0
        || uriMakeRangeOwnerW(
            revertMask,
            URI_NORMALIZE_USER_INFO as ::core::ffi::c_int as ::core::ffi::c_uint,
            &raw mut (*uri).userInfo,
            memory,
        ) == 0
        || uriMakeRangeOwnerW(
            revertMask,
            URI_NORMALIZE_QUERY as ::core::ffi::c_int as ::core::ffi::c_uint,
            &raw mut (*uri).query,
            memory,
        ) == 0
        || uriMakeRangeOwnerW(
            revertMask,
            URI_NORMALIZE_FRAGMENT as ::core::ffi::c_int as ::core::ffi::c_uint,
            &raw mut (*uri).fragment,
            memory,
        ) == 0
    {
        return URI_FALSE;
    }
    if *revertMask & URI_NORMALIZE_HOST as ::core::ffi::c_int as ::core::ffi::c_uint
        == 0 as ::core::ffi::c_uint
    {
        if php_zend_type_core::ptr_is_present((*uri).hostData.ipFuture.first.is_null()) {
            if uriMakeRangeOwnerW(
                revertMask,
                URI_NORMALIZE_HOST as ::core::ffi::c_int as ::core::ffi::c_uint,
                &raw mut (*uri).hostData.ipFuture,
                memory,
            ) == 0
            {
                return URI_FALSE;
            }
            (*uri).hostText.first = (*uri).hostData.ipFuture.first;
            (*uri).hostText.afterLast = (*uri).hostData.ipFuture.afterLast;
        } else if php_zend_type_core::ptr_is_present((*uri).hostText.first.is_null()) {
            if uriMakeRangeOwnerW(
                revertMask,
                URI_NORMALIZE_HOST as ::core::ffi::c_int as ::core::ffi::c_uint,
                &raw mut (*uri).hostText,
                memory,
            ) == 0
            {
                return URI_FALSE;
            }
        }
    }
    if *revertMask & URI_NORMALIZE_PATH as ::core::ffi::c_int as ::core::ffi::c_uint
        == 0 as ::core::ffi::c_uint
    {
        while php_zend_type_core::ptr_is_present(walker.is_null()) {
            if uriMakeRangeOwnerW(
                revertMask,
                0 as ::core::ffi::c_uint,
                &raw mut (*walker).text,
                memory,
            ) == 0
            {
                let mut ranger: *mut UriPathSegmentW = (*uri).pathHead;
                while ranger != walker {
                    let next: *mut UriPathSegmentW = (*ranger).next
                        as *mut UriPathSegmentW;
                    if php_zend_type_core::ptr_is_present((*ranger).text.first.is_null())
                        && php_zend_type_core::ptr_is_present((*ranger).text.afterLast.is_null())
                        && (*ranger).text.afterLast > (*ranger).text.first
                    {
                        (*memory)
                            .free
                            .expect(
                                "non-null function pointer",
                            )(
                            memory as *mut UriMemoryManagerStruct,
                            (*ranger).text.first as *mut wchar_t
                                as *mut ::core::ffi::c_void,
                        );
                    }
                    (*memory)
                        .free
                        .expect(
                            "non-null function pointer",
                        )(
                        memory as *mut UriMemoryManagerStruct,
                        ranger as *mut ::core::ffi::c_void,
                    );
                    ranger = next;
                }
                while php_zend_type_core::ptr_is_present(walker.is_null()) {
                    let next_0: *mut UriPathSegmentW = (*walker).next
                        as *mut UriPathSegmentW;
                    (*memory)
                        .free
                        .expect(
                            "non-null function pointer",
                        )(
                        memory as *mut UriMemoryManagerStruct,
                        walker as *mut ::core::ffi::c_void,
                    );
                    walker = next_0;
                }
                (*uri).pathHead = ::core::ptr::null_mut::<UriPathSegmentW>();
                (*uri).pathTail = ::core::ptr::null_mut::<UriPathSegmentW>();
                return URI_FALSE;
            }
            walker = (*walker).next as *mut UriPathSegmentW;
        }
        *revertMask |= URI_NORMALIZE_PATH as ::core::ffi::c_int as ::core::ffi::c_uint;
    }
    if uriMakeRangeOwnerW(
        revertMask,
        0 as ::core::ffi::c_uint,
        &raw mut (*uri).portText,
        memory,
    ) == 0
    {
        return URI_FALSE;
    }
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriNormalizeSyntaxMaskRequiredW(
    mut uri: *const UriUriW,
) -> ::core::ffi::c_uint {
    let mut outMask: ::core::ffi::c_uint = URI_NORMALIZED as ::core::ffi::c_int
        as ::core::ffi::c_uint;
    uriNormalizeSyntaxMaskRequiredExW(uri, &raw mut outMask);
    return outMask;
}
#[no_mangle]
pub unsafe extern "C" fn uriNormalizeSyntaxMaskRequiredExW(
    mut uri: *const UriUriW,
    mut outMask: *mut ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    let memory: *mut UriMemoryManager = ::core::ptr::null_mut::<UriMemoryManager>();
    let mut writeableClone: UriUriW = UriUriStructW {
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
    if php_zend_type_core::ptr_is_absent(uri.is_null()) || php_zend_type_core::ptr_is_absent(outMask.is_null()) {
        return URI_ERROR_NULL;
    }
    memcpy(
        &raw mut writeableClone as *mut ::core::ffi::c_void,
        uri as *const ::core::ffi::c_void,
        (1 as size_t).wrapping_mul(::core::mem::size_of::<UriUriW>() as size_t),
    );
    uriNormalizeSyntaxEngineW(
        &raw mut writeableClone,
        0 as ::core::ffi::c_uint,
        outMask,
        memory,
    );
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriNormalizeSyntaxExW(
    mut uri: *mut UriUriW,
    mut mask: ::core::ffi::c_uint,
) -> ::core::ffi::c_int {
    return uriNormalizeSyntaxExMmW(
        uri,
        mask,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriNormalizeSyntaxExMmW(
    mut uri: *mut UriUriW,
    mut mask: ::core::ffi::c_uint,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    return uriNormalizeSyntaxEngineW(
        uri,
        mask,
        ::core::ptr::null_mut::<::core::ffi::c_uint>(),
        memory,
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriNormalizeSyntaxW(
    mut uri: *mut UriUriW,
) -> ::core::ffi::c_int {
    return uriNormalizeSyntaxExW(uri, -(1 as ::core::ffi::c_int) as ::core::ffi::c_uint);
}
unsafe extern "C" fn uriPastLeadingZerosW(
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> *const wchar_t {
    let mut remainderFirst: *const wchar_t = first;
    while remainderFirst < afterLast
        && *remainderFirst.offset(0 as ::core::ffi::c_int as isize) == '0' as i32
    {
        remainderFirst = remainderFirst.offset(1);
    }
    if remainderFirst == afterLast {
        remainderFirst = remainderFirst.offset(-1);
    }
    return remainderFirst;
}
unsafe extern "C" fn uriDropLeadingZerosInplaceW(
    mut first: *mut wchar_t,
    mut afterLast: *mut *const wchar_t,
) {
    if first == *afterLast as *mut wchar_t {
        return;
    }
    let remainderFirst: *const wchar_t = uriPastLeadingZerosW(first, *afterLast)
        as *const wchar_t;
    if remainderFirst > first as *const wchar_t {
        let remainderLen: size_t = (*afterLast).offset_from(remainderFirst)
            as ::core::ffi::c_long as size_t;
        memmove(
            first as *mut ::core::ffi::c_void,
            remainderFirst as *const ::core::ffi::c_void,
            remainderLen.wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t),
        );
        *first.offset(remainderLen as isize) = '\0' as i32 as wchar_t;
        *afterLast = first.offset(remainderLen as isize);
    }
}
unsafe extern "C" fn uriAdvancePastLeadingZerosW(
    mut first: *mut *const wchar_t,
    mut afterLast: *const wchar_t,
) {
    if *first == afterLast {
        return;
    }
    let remainderFirst: *const wchar_t = uriPastLeadingZerosW(*first, afterLast)
        as *const wchar_t;
    *first = remainderFirst;
}
#[inline]
unsafe extern "C" fn uriNormalizeSyntaxEngineW(
    mut uri: *mut UriUriW,
    mut inMask: ::core::ffi::c_uint,
    mut outMask: *mut ::core::ffi::c_uint,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    let mut revertMask: ::core::ffi::c_uint = URI_NORMALIZED as ::core::ffi::c_int
        as ::core::ffi::c_uint;
    php_zend_type_core::ptr_is_absent(outMask.is_null());
    if php_zend_type_core::ptr_is_absent(uri.is_null()) {
        if php_zend_type_core::ptr_is_present(outMask.is_null()) {
            *outMask = URI_NORMALIZED as ::core::ffi::c_int as ::core::ffi::c_uint;
            return URI_SUCCESS;
        } else {
            return URI_ERROR_NULL
        }
    }
    if php_zend_type_core::ptr_is_present(outMask.is_null()) {
        *outMask = URI_NORMALIZED as ::core::ffi::c_int as ::core::ffi::c_uint;
    } else if inMask == URI_NORMALIZED as ::core::ffi::c_int as ::core::ffi::c_uint {
        return URI_SUCCESS
    }
    if php_zend_type_core::ptr_is_present(outMask.is_null()) {
        let normalizeScheme: UriBool = uriContainsUppercaseLettersW(
            (*uri).scheme.first,
            (*uri).scheme.afterLast,
        ) as UriBool;
        let normalizeHostCase: UriBool = uriContainsUppercaseLettersW(
            (*uri).hostText.first,
            (*uri).hostText.afterLast,
        ) as UriBool;
        if php_zend_type_core::value_is_nonzero(normalizeScheme) {
            *outMask
                |= URI_NORMALIZE_SCHEME as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        if php_zend_type_core::value_is_nonzero(normalizeHostCase) {
            *outMask |= URI_NORMALIZE_HOST as ::core::ffi::c_int as ::core::ffi::c_uint;
        } else {
            let normalizeHostPrecent: UriBool = uriContainsUglyPercentEncodingW(
                (*uri).hostText.first,
                (*uri).hostText.afterLast,
            ) as UriBool;
            if php_zend_type_core::value_is_nonzero(normalizeHostPrecent) {
                *outMask
                    |= URI_NORMALIZE_HOST as ::core::ffi::c_int as ::core::ffi::c_uint;
            }
        }
    } else {
        if inMask & URI_NORMALIZE_SCHEME as ::core::ffi::c_int as ::core::ffi::c_uint
            != 0 && php_zend_type_core::ptr_is_present((*uri).scheme.first.is_null())
        {
            if php_zend_type_core::value_is_nonzero((*uri).owner) {
                uriLowercaseInplaceW((*uri).scheme.first, (*uri).scheme.afterLast);
            } else {
                if uriLowercaseMallocW(
                    &raw mut (*uri).scheme.first,
                    &raw mut (*uri).scheme.afterLast,
                    memory,
                ) == 0
                {
                    uriPreventLeakageW(uri, revertMask, memory);
                    return URI_ERROR_MALLOC;
                }
                revertMask
                    |= URI_NORMALIZE_SCHEME as ::core::ffi::c_int as ::core::ffi::c_uint;
            }
        }
        if inMask & URI_NORMALIZE_HOST as ::core::ffi::c_int as ::core::ffi::c_uint != 0
        {
            if php_zend_type_core::ptr_is_present((*uri).hostData.ipFuture.first.is_null()) {
                if php_zend_type_core::value_is_nonzero((*uri).owner) {
                    uriLowercaseInplaceW(
                        (*uri).hostData.ipFuture.first,
                        (*uri).hostData.ipFuture.afterLast,
                    );
                } else {
                    if uriLowercaseMallocW(
                        &raw mut (*uri).hostData.ipFuture.first,
                        &raw mut (*uri).hostData.ipFuture.afterLast,
                        memory,
                    ) == 0
                    {
                        uriPreventLeakageW(uri, revertMask, memory);
                        return URI_ERROR_MALLOC;
                    }
                    revertMask
                        |= URI_NORMALIZE_HOST as ::core::ffi::c_int
                            as ::core::ffi::c_uint;
                }
                (*uri).hostText.first = (*uri).hostData.ipFuture.first;
                (*uri).hostText.afterLast = (*uri).hostData.ipFuture.afterLast;
            } else if php_zend_type_core::ptr_is_present((*uri).hostText.first.is_null()) && php_zend_type_core::ptr_is_absent((*uri).hostData.ip4.is_null()) {
                if php_zend_type_core::value_is_nonzero((*uri).owner) {
                    uriFixPercentEncodingInplaceW(
                        (*uri).hostText.first,
                        &raw mut (*uri).hostText.afterLast,
                    );
                } else {
                    if uriFixPercentEncodingMallocW(
                        &raw mut (*uri).hostText.first,
                        &raw mut (*uri).hostText.afterLast,
                        memory,
                    ) == 0
                    {
                        uriPreventLeakageW(uri, revertMask, memory);
                        return URI_ERROR_MALLOC;
                    }
                    revertMask
                        |= URI_NORMALIZE_HOST as ::core::ffi::c_int
                            as ::core::ffi::c_uint;
                }
                uriLowercaseInplaceExceptPercentEncodingW(
                    (*uri).hostText.first,
                    (*uri).hostText.afterLast,
                );
            }
        }
    }
    if php_zend_type_core::ptr_is_present(outMask.is_null()) {
        if php_zend_type_core::ptr_is_present((*uri).portText.first.is_null()) {
            let portLen: size_t = (*uri)
                .portText
                .afterLast
                .offset_from((*uri).portText.first) as ::core::ffi::c_long as size_t;
            if portLen > 1 as size_t
                && *(*uri).portText.first.offset(0 as ::core::ffi::c_int as isize)
                    == '0' as i32
            {
                *outMask
                    |= URI_NORMALIZE_PORT as ::core::ffi::c_int as ::core::ffi::c_uint;
            }
        }
    } else if inMask & URI_NORMALIZE_PORT as ::core::ffi::c_int as ::core::ffi::c_uint
        != 0 && php_zend_type_core::ptr_is_present((*uri).portText.first.is_null())
    {
        if php_zend_type_core::value_is_nonzero((*uri).owner) {
            uriDropLeadingZerosInplaceW(
                (*uri).portText.first as *mut wchar_t,
                &raw mut (*uri).portText.afterLast,
            );
        } else {
            uriAdvancePastLeadingZerosW(
                &raw mut (*uri).portText.first,
                (*uri).portText.afterLast,
            );
        }
    }
    if php_zend_type_core::ptr_is_present(outMask.is_null()) {
        let normalizeUserInfo: UriBool = uriContainsUglyPercentEncodingW(
            (*uri).userInfo.first,
            (*uri).userInfo.afterLast,
        ) as UriBool;
        if php_zend_type_core::value_is_nonzero(normalizeUserInfo) {
            *outMask
                |= URI_NORMALIZE_USER_INFO as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
    } else if inMask
        & URI_NORMALIZE_USER_INFO as ::core::ffi::c_int as ::core::ffi::c_uint != 0
        && php_zend_type_core::ptr_is_present((*uri).userInfo.first.is_null())
    {
        if php_zend_type_core::value_is_nonzero((*uri).owner) {
            uriFixPercentEncodingInplaceW(
                (*uri).userInfo.first,
                &raw mut (*uri).userInfo.afterLast,
            );
        } else {
            if uriFixPercentEncodingMallocW(
                &raw mut (*uri).userInfo.first,
                &raw mut (*uri).userInfo.afterLast,
                memory,
            ) == 0
            {
                uriPreventLeakageW(uri, revertMask, memory);
                return URI_ERROR_MALLOC;
            }
            revertMask
                |= URI_NORMALIZE_USER_INFO as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
    }
    if php_zend_type_core::ptr_is_present(outMask.is_null()) {
        let mut walker: *const UriPathSegmentW = (*uri).pathHead;
        while php_zend_type_core::ptr_is_present(walker.is_null()) {
            let first: *const wchar_t = (*walker).text.first;
            let afterLast: *const wchar_t = (*walker).text.afterLast;
            if php_zend_type_core::ptr_is_present(first.is_null()) && php_zend_type_core::ptr_is_present(afterLast.is_null()) && afterLast > first
                && (afterLast.offset_from(first) as ::core::ffi::c_long
                    == 1 as ::core::ffi::c_long
                    && *first.offset(0 as ::core::ffi::c_int as isize) == '.' as i32
                    || afterLast.offset_from(first) as ::core::ffi::c_long
                        == 2 as ::core::ffi::c_long
                        && *first.offset(0 as ::core::ffi::c_int as isize) == '.' as i32
                        && *first.offset(1 as ::core::ffi::c_int as isize) == '.' as i32
                    || uriContainsUglyPercentEncodingW(first, afterLast) != 0)
            {
                *outMask
                    |= URI_NORMALIZE_PATH as ::core::ffi::c_int as ::core::ffi::c_uint;
                break;
            } else {
                walker = (*walker).next;
            }
        }
    } else if inMask & URI_NORMALIZE_PATH as ::core::ffi::c_int as ::core::ffi::c_uint
        != 0
    {
        let mut walker_0: *mut UriPathSegmentW = ::core::ptr::null_mut::<
            UriPathSegmentW,
        >();
        let relative: UriBool = if php_zend_type_core::ptr_is_absent((*uri).scheme.first.is_null())
            && php_zend_type_core::value_is_zero((*uri).absolutePath)
        {
            URI_TRUE
        } else {
            URI_FALSE
        };
        walker_0 = (*uri).pathHead;
        if php_zend_type_core::value_is_nonzero((*uri).owner) {
            while php_zend_type_core::ptr_is_present(walker_0.is_null()) {
                uriFixPercentEncodingInplaceW(
                    (*walker_0).text.first,
                    &raw mut (*walker_0).text.afterLast,
                );
                walker_0 = (*walker_0).next as *mut UriPathSegmentW;
            }
        } else {
            while php_zend_type_core::ptr_is_present(walker_0.is_null()) {
                if uriFixPercentEncodingMallocW(
                    &raw mut (*walker_0).text.first,
                    &raw mut (*walker_0).text.afterLast,
                    memory,
                ) == 0
                {
                    uriPreventLeakageW(uri, revertMask, memory);
                    return URI_ERROR_MALLOC;
                }
                walker_0 = (*walker_0).next as *mut UriPathSegmentW;
            }
            revertMask
                |= URI_NORMALIZE_PATH as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        if uriRemoveDotSegmentsExW(
            uri,
            relative,
            ((*uri).owner == URI_TRUE
                || revertMask
                    & URI_NORMALIZE_PATH as ::core::ffi::c_int as ::core::ffi::c_uint
                    != 0 as ::core::ffi::c_uint) as ::core::ffi::c_int,
            memory,
        ) == 0
        {
            uriPreventLeakageW(uri, revertMask, memory);
            return URI_ERROR_MALLOC;
        }
        uriFixEmptyTrailSegmentW(uri, memory);
    }
    if php_zend_type_core::ptr_is_present(outMask.is_null()) {
        let normalizeQuery: UriBool = uriContainsUglyPercentEncodingW(
            (*uri).query.first,
            (*uri).query.afterLast,
        ) as UriBool;
        let normalizeFragment: UriBool = uriContainsUglyPercentEncodingW(
            (*uri).fragment.first,
            (*uri).fragment.afterLast,
        ) as UriBool;
        if php_zend_type_core::value_is_nonzero(normalizeQuery) {
            *outMask |= URI_NORMALIZE_QUERY as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
        if php_zend_type_core::value_is_nonzero(normalizeFragment) {
            *outMask
                |= URI_NORMALIZE_FRAGMENT as ::core::ffi::c_int as ::core::ffi::c_uint;
        }
    } else {
        if inMask & URI_NORMALIZE_QUERY as ::core::ffi::c_int as ::core::ffi::c_uint != 0
            && php_zend_type_core::ptr_is_present((*uri).query.first.is_null())
        {
            if php_zend_type_core::value_is_nonzero((*uri).owner) {
                uriFixPercentEncodingInplaceW(
                    (*uri).query.first,
                    &raw mut (*uri).query.afterLast,
                );
            } else {
                if uriFixPercentEncodingMallocW(
                    &raw mut (*uri).query.first,
                    &raw mut (*uri).query.afterLast,
                    memory,
                ) == 0
                {
                    uriPreventLeakageW(uri, revertMask, memory);
                    return URI_ERROR_MALLOC;
                }
                revertMask
                    |= URI_NORMALIZE_QUERY as ::core::ffi::c_int as ::core::ffi::c_uint;
            }
        }
        if inMask & URI_NORMALIZE_FRAGMENT as ::core::ffi::c_int as ::core::ffi::c_uint
            != 0 && php_zend_type_core::ptr_is_present((*uri).fragment.first.is_null())
        {
            if php_zend_type_core::value_is_nonzero((*uri).owner) {
                uriFixPercentEncodingInplaceW(
                    (*uri).fragment.first,
                    &raw mut (*uri).fragment.afterLast,
                );
            } else {
                if uriFixPercentEncodingMallocW(
                    &raw mut (*uri).fragment.first,
                    &raw mut (*uri).fragment.afterLast,
                    memory,
                ) == 0
                {
                    uriPreventLeakageW(uri, revertMask, memory);
                    return URI_ERROR_MALLOC;
                }
                revertMask
                    |= URI_NORMALIZE_FRAGMENT as ::core::ffi::c_int
                        as ::core::ffi::c_uint;
            }
        }
    }
    if php_zend_type_core::ptr_is_absent(outMask.is_null()) && php_zend_type_core::value_is_zero((*uri).owner) {
        if uriMakeOwnerEngineW(uri, &raw mut revertMask, memory) == 0 {
            uriPreventLeakageW(uri, revertMask, memory);
            return URI_ERROR_MALLOC;
        }
        (*uri).owner = URI_TRUE as UriBool;
    }
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriMakeOwnerMmW(
    mut uri: *mut UriUriW,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    let mut revertMask: ::core::ffi::c_uint = URI_NORMALIZED as ::core::ffi::c_int
        as ::core::ffi::c_uint;
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    if php_zend_type_core::ptr_is_absent(uri.is_null()) {
        return URI_ERROR_NULL;
    }
    if (*uri).owner == URI_TRUE {
        return URI_SUCCESS;
    }
    if uriMakeOwnerEngineW(uri, &raw mut revertMask, memory) == 0 {
        uriPreventLeakageW(uri, revertMask, memory);
        return URI_ERROR_MALLOC;
    }
    (*uri).owner = URI_TRUE as UriBool;
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriMakeOwnerW(mut uri: *mut UriUriW) -> ::core::ffi::c_int {
    return uriMakeOwnerMmW(uri, ::core::ptr::null_mut::<UriMemoryManager>());
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
