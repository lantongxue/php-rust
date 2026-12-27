extern "C" {
    fn uriResetUriA(uri: *mut UriUriA);
    fn uriCopyRangeAsNeededA(
        destRange: *mut UriTextRangeA,
        sourceRange: *const UriTextRangeA,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    fn uriResetUriW(uri: *mut UriUriW);
    fn uriCopyRangeAsNeededW(
        destRange: *mut UriTextRangeW,
        sourceRange: *const UriTextRangeW,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    static mut defaultMemoryManager: UriMemoryManager;
    fn uriMemoryManagerIsComplete(memory: *const UriMemoryManager) -> UriBool;
    fn uriPreventLeakageA(
        uri: *mut UriUriA,
        revertMask: ::core::ffi::c_uint,
        memory: *mut UriMemoryManager,
    );
    fn uriPreventLeakageW(
        uri: *mut UriUriW,
        revertMask: ::core::ffi::c_uint,
        memory: *mut UriMemoryManager,
    );
}
pub type UriBool = ::core::ffi::c_int;
pub type size_t = usize;
pub type wchar_t = i32;
pub type UriIp4Struct = php_zend_layout::Uriip4struct;
pub type UriIp4 = UriIp4Struct;
pub type UriIp6Struct = php_zend_layout::Uriip6struct;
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
pub const URI_ERROR_NULL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const URI_ERROR_MALLOC: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const URI_ERROR_MEMORY_MANAGER_INCOMPLETE: ::core::ffi::c_int = 10
    as ::core::ffi::c_int;
unsafe extern "C" fn uriPreventLeakageAfterCopyA(
    mut uri: *mut UriUriA,
    mut revertMask: ::core::ffi::c_uint,
    mut memory: *mut UriMemoryManager,
) {
    uriPreventLeakageA(uri, revertMask, memory);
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
    } else if php_zend_type_core::ptr_is_present((*uri).hostData.ip6.is_null()) {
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
    if revertMask & URI_NORMALIZE_PORT as ::core::ffi::c_int as ::core::ffi::c_uint != 0
    {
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
}
#[no_mangle]
pub unsafe extern "C" fn uriCopyUriMmA(
    mut destUri: *mut UriUriA,
    mut sourceUri: *const UriUriA,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    let mut revertMask: ::core::ffi::c_uint = URI_NORMALIZED as ::core::ffi::c_int
        as ::core::ffi::c_uint;
    if php_zend_type_core::ptr_is_absent(sourceUri.is_null()) || php_zend_type_core::ptr_is_absent(destUri.is_null()) {
        return URI_ERROR_NULL;
    }
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    uriResetUriA(destUri);
    if uriCopyRangeAsNeededA(
        &raw mut (*destUri).scheme,
        &raw const (*sourceUri).scheme,
        memory,
    ) == URI_FALSE
    {
        return URI_ERROR_MALLOC;
    }
    revertMask |= URI_NORMALIZE_SCHEME as ::core::ffi::c_int as ::core::ffi::c_uint;
    if uriCopyRangeAsNeededA(
        &raw mut (*destUri).userInfo,
        &raw const (*sourceUri).userInfo,
        memory,
    ) == URI_FALSE
    {
        uriPreventLeakageAfterCopyA(destUri, revertMask, memory);
        return URI_ERROR_MALLOC;
    }
    revertMask |= URI_NORMALIZE_USER_INFO as ::core::ffi::c_int as ::core::ffi::c_uint;
    if uriCopyRangeAsNeededA(
        &raw mut (*destUri).hostText,
        &raw const (*sourceUri).hostText,
        memory,
    ) == URI_FALSE
    {
        uriPreventLeakageAfterCopyA(destUri, revertMask, memory);
        return URI_ERROR_MALLOC;
    }
    revertMask |= URI_NORMALIZE_HOST as ::core::ffi::c_int as ::core::ffi::c_uint;
    if php_zend_type_core::ptr_is_absent((*sourceUri).hostData.ip4.is_null()) {
        (*destUri).hostData.ip4 = ::core::ptr::null_mut::<UriIp4>();
    } else {
        (*destUri).hostData.ip4 = (*memory)
            .malloc
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            ::core::mem::size_of::<UriIp4>() as size_t,
        ) as *mut UriIp4;
        if php_zend_type_core::ptr_is_absent((*destUri).hostData.ip4.is_null()) {
            uriPreventLeakageAfterCopyA(destUri, revertMask, memory);
            return URI_ERROR_MALLOC;
        }
        *(*destUri).hostData.ip4 = *(*sourceUri).hostData.ip4;
    }
    if php_zend_type_core::ptr_is_absent((*sourceUri).hostData.ip6.is_null()) {
        (*destUri).hostData.ip6 = ::core::ptr::null_mut::<UriIp6>();
    } else {
        (*destUri).hostData.ip6 = (*memory)
            .malloc
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            ::core::mem::size_of::<UriIp6>() as size_t,
        ) as *mut UriIp6;
        if php_zend_type_core::ptr_is_absent((*destUri).hostData.ip6.is_null()) {
            uriPreventLeakageAfterCopyA(destUri, revertMask, memory);
            return URI_ERROR_MALLOC;
        }
        *(*destUri).hostData.ip6 = *(*sourceUri).hostData.ip6;
    }
    if php_zend_type_core::ptr_is_present((*sourceUri).hostData.ipFuture.first.is_null()) {
        (*destUri).hostData.ipFuture.first = (*destUri).hostText.first;
        (*destUri).hostData.ipFuture.afterLast = (*destUri).hostText.afterLast;
    } else if uriCopyRangeAsNeededA(
        &raw mut (*destUri).hostData.ipFuture,
        &raw const (*sourceUri).hostData.ipFuture,
        memory,
    ) == URI_FALSE
    {
        uriPreventLeakageAfterCopyA(destUri, revertMask, memory);
        return URI_ERROR_MALLOC;
    }
    if uriCopyRangeAsNeededA(
        &raw mut (*destUri).portText,
        &raw const (*sourceUri).portText,
        memory,
    ) == URI_FALSE
    {
        uriPreventLeakageAfterCopyA(destUri, revertMask, memory);
        return URI_ERROR_MALLOC;
    }
    revertMask |= URI_NORMALIZE_PORT as ::core::ffi::c_int as ::core::ffi::c_uint;
    (*destUri).pathHead = ::core::ptr::null_mut::<UriPathSegmentA>();
    (*destUri).pathTail = ::core::ptr::null_mut::<UriPathSegmentA>();
    if php_zend_type_core::ptr_is_present((*sourceUri).pathHead.is_null()) {
        let mut sourceWalker: *mut UriPathSegmentA = (*sourceUri).pathHead;
        let mut destPrev: *mut UriPathSegmentA = ::core::ptr::null_mut::<
            UriPathSegmentA,
        >();
        while php_zend_type_core::ptr_is_present(sourceWalker.is_null()) {
            let mut destWalker: *mut UriPathSegmentA = (*memory)
                .malloc
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                ::core::mem::size_of::<UriPathSegmentA>() as size_t,
            ) as *mut UriPathSegmentA;
            if php_zend_type_core::ptr_is_absent(destWalker.is_null()) {
                uriPreventLeakageAfterCopyA(destUri, revertMask, memory);
                return URI_ERROR_MALLOC;
            }
            (*destWalker).text.first = ::core::ptr::null::<::core::ffi::c_char>();
            (*destWalker).text.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
            (*destWalker).next = ::core::ptr::null_mut::<UriPathSegmentStructA>();
            (*destWalker).reserved = NULL;
            if php_zend_type_core::ptr_is_absent((*destUri).pathHead.is_null()) {
                (*destUri).pathHead = destWalker;
                revertMask
                    |= URI_NORMALIZE_PATH as ::core::ffi::c_int as ::core::ffi::c_uint;
            }
            if uriCopyRangeAsNeededA(
                &raw mut (*destWalker).text,
                &raw mut (*sourceWalker).text,
                memory,
            ) == URI_FALSE
            {
                if (*destUri).pathHead != destWalker {
                    (*memory)
                        .free
                        .expect(
                            "non-null function pointer",
                        )(
                        memory as *mut UriMemoryManagerStruct,
                        destWalker as *mut ::core::ffi::c_void,
                    );
                }
                uriPreventLeakageAfterCopyA(destUri, revertMask, memory);
                return URI_ERROR_MALLOC;
            }
            if php_zend_type_core::ptr_is_present(destPrev.is_null()) {
                (*destPrev).next = destWalker as *mut UriPathSegmentStructA;
            }
            destPrev = destWalker;
            sourceWalker = (*sourceWalker).next as *mut UriPathSegmentA;
            (*destUri).pathTail = destWalker;
        }
    }
    if uriCopyRangeAsNeededA(
        &raw mut (*destUri).query,
        &raw const (*sourceUri).query,
        memory,
    ) == URI_FALSE
    {
        uriPreventLeakageAfterCopyA(destUri, revertMask, memory);
        return URI_ERROR_MALLOC;
    }
    revertMask |= URI_NORMALIZE_QUERY as ::core::ffi::c_int as ::core::ffi::c_uint;
    if uriCopyRangeAsNeededA(
        &raw mut (*destUri).fragment,
        &raw const (*sourceUri).fragment,
        memory,
    ) == URI_FALSE
    {
        uriPreventLeakageAfterCopyA(destUri, revertMask, memory);
        return URI_ERROR_MALLOC;
    }
    (*destUri).absolutePath = (*sourceUri).absolutePath;
    (*destUri).owner = URI_TRUE as UriBool;
    (*destUri).reserved = NULL;
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriCopyUriA(
    mut destUri: *mut UriUriA,
    mut sourceUri: *const UriUriA,
) -> ::core::ffi::c_int {
    return uriCopyUriMmA(
        destUri,
        sourceUri,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
unsafe extern "C" fn uriPreventLeakageAfterCopyW(
    mut uri: *mut UriUriW,
    mut revertMask: ::core::ffi::c_uint,
    mut memory: *mut UriMemoryManager,
) {
    uriPreventLeakageW(uri, revertMask, memory);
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
    } else if php_zend_type_core::ptr_is_present((*uri).hostData.ip6.is_null()) {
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
    if revertMask & URI_NORMALIZE_PORT as ::core::ffi::c_int as ::core::ffi::c_uint != 0
    {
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
}
#[no_mangle]
pub unsafe extern "C" fn uriCopyUriMmW(
    mut destUri: *mut UriUriW,
    mut sourceUri: *const UriUriW,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    let mut revertMask: ::core::ffi::c_uint = URI_NORMALIZED as ::core::ffi::c_int
        as ::core::ffi::c_uint;
    if php_zend_type_core::ptr_is_absent(sourceUri.is_null()) || php_zend_type_core::ptr_is_absent(destUri.is_null()) {
        return URI_ERROR_NULL;
    }
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    uriResetUriW(destUri);
    if uriCopyRangeAsNeededW(
        &raw mut (*destUri).scheme,
        &raw const (*sourceUri).scheme,
        memory,
    ) == URI_FALSE
    {
        return URI_ERROR_MALLOC;
    }
    revertMask |= URI_NORMALIZE_SCHEME as ::core::ffi::c_int as ::core::ffi::c_uint;
    if uriCopyRangeAsNeededW(
        &raw mut (*destUri).userInfo,
        &raw const (*sourceUri).userInfo,
        memory,
    ) == URI_FALSE
    {
        uriPreventLeakageAfterCopyW(destUri, revertMask, memory);
        return URI_ERROR_MALLOC;
    }
    revertMask |= URI_NORMALIZE_USER_INFO as ::core::ffi::c_int as ::core::ffi::c_uint;
    if uriCopyRangeAsNeededW(
        &raw mut (*destUri).hostText,
        &raw const (*sourceUri).hostText,
        memory,
    ) == URI_FALSE
    {
        uriPreventLeakageAfterCopyW(destUri, revertMask, memory);
        return URI_ERROR_MALLOC;
    }
    revertMask |= URI_NORMALIZE_HOST as ::core::ffi::c_int as ::core::ffi::c_uint;
    if php_zend_type_core::ptr_is_absent((*sourceUri).hostData.ip4.is_null()) {
        (*destUri).hostData.ip4 = ::core::ptr::null_mut::<UriIp4>();
    } else {
        (*destUri).hostData.ip4 = (*memory)
            .malloc
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            ::core::mem::size_of::<UriIp4>() as size_t,
        ) as *mut UriIp4;
        if php_zend_type_core::ptr_is_absent((*destUri).hostData.ip4.is_null()) {
            uriPreventLeakageAfterCopyW(destUri, revertMask, memory);
            return URI_ERROR_MALLOC;
        }
        *(*destUri).hostData.ip4 = *(*sourceUri).hostData.ip4;
    }
    if php_zend_type_core::ptr_is_absent((*sourceUri).hostData.ip6.is_null()) {
        (*destUri).hostData.ip6 = ::core::ptr::null_mut::<UriIp6>();
    } else {
        (*destUri).hostData.ip6 = (*memory)
            .malloc
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            ::core::mem::size_of::<UriIp6>() as size_t,
        ) as *mut UriIp6;
        if php_zend_type_core::ptr_is_absent((*destUri).hostData.ip6.is_null()) {
            uriPreventLeakageAfterCopyW(destUri, revertMask, memory);
            return URI_ERROR_MALLOC;
        }
        *(*destUri).hostData.ip6 = *(*sourceUri).hostData.ip6;
    }
    if php_zend_type_core::ptr_is_present((*sourceUri).hostData.ipFuture.first.is_null()) {
        (*destUri).hostData.ipFuture.first = (*destUri).hostText.first;
        (*destUri).hostData.ipFuture.afterLast = (*destUri).hostText.afterLast;
    } else if uriCopyRangeAsNeededW(
        &raw mut (*destUri).hostData.ipFuture,
        &raw const (*sourceUri).hostData.ipFuture,
        memory,
    ) == URI_FALSE
    {
        uriPreventLeakageAfterCopyW(destUri, revertMask, memory);
        return URI_ERROR_MALLOC;
    }
    if uriCopyRangeAsNeededW(
        &raw mut (*destUri).portText,
        &raw const (*sourceUri).portText,
        memory,
    ) == URI_FALSE
    {
        uriPreventLeakageAfterCopyW(destUri, revertMask, memory);
        return URI_ERROR_MALLOC;
    }
    revertMask |= URI_NORMALIZE_PORT as ::core::ffi::c_int as ::core::ffi::c_uint;
    (*destUri).pathHead = ::core::ptr::null_mut::<UriPathSegmentW>();
    (*destUri).pathTail = ::core::ptr::null_mut::<UriPathSegmentW>();
    if php_zend_type_core::ptr_is_present((*sourceUri).pathHead.is_null()) {
        let mut sourceWalker: *mut UriPathSegmentW = (*sourceUri).pathHead;
        let mut destPrev: *mut UriPathSegmentW = ::core::ptr::null_mut::<
            UriPathSegmentW,
        >();
        while php_zend_type_core::ptr_is_present(sourceWalker.is_null()) {
            let mut destWalker: *mut UriPathSegmentW = (*memory)
                .malloc
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                ::core::mem::size_of::<UriPathSegmentW>() as size_t,
            ) as *mut UriPathSegmentW;
            if php_zend_type_core::ptr_is_absent(destWalker.is_null()) {
                uriPreventLeakageAfterCopyW(destUri, revertMask, memory);
                return URI_ERROR_MALLOC;
            }
            (*destWalker).text.first = ::core::ptr::null::<wchar_t>();
            (*destWalker).text.afterLast = ::core::ptr::null::<wchar_t>();
            (*destWalker).next = ::core::ptr::null_mut::<UriPathSegmentStructW>();
            (*destWalker).reserved = NULL_0;
            if php_zend_type_core::ptr_is_absent((*destUri).pathHead.is_null()) {
                (*destUri).pathHead = destWalker;
                revertMask
                    |= URI_NORMALIZE_PATH as ::core::ffi::c_int as ::core::ffi::c_uint;
            }
            if uriCopyRangeAsNeededW(
                &raw mut (*destWalker).text,
                &raw mut (*sourceWalker).text,
                memory,
            ) == URI_FALSE
            {
                if (*destUri).pathHead != destWalker {
                    (*memory)
                        .free
                        .expect(
                            "non-null function pointer",
                        )(
                        memory as *mut UriMemoryManagerStruct,
                        destWalker as *mut ::core::ffi::c_void,
                    );
                }
                uriPreventLeakageAfterCopyW(destUri, revertMask, memory);
                return URI_ERROR_MALLOC;
            }
            if php_zend_type_core::ptr_is_present(destPrev.is_null()) {
                (*destPrev).next = destWalker as *mut UriPathSegmentStructW;
            }
            destPrev = destWalker;
            sourceWalker = (*sourceWalker).next as *mut UriPathSegmentW;
            (*destUri).pathTail = destWalker;
        }
    }
    if uriCopyRangeAsNeededW(
        &raw mut (*destUri).query,
        &raw const (*sourceUri).query,
        memory,
    ) == URI_FALSE
    {
        uriPreventLeakageAfterCopyW(destUri, revertMask, memory);
        return URI_ERROR_MALLOC;
    }
    revertMask |= URI_NORMALIZE_QUERY as ::core::ffi::c_int as ::core::ffi::c_uint;
    if uriCopyRangeAsNeededW(
        &raw mut (*destUri).fragment,
        &raw const (*sourceUri).fragment,
        memory,
    ) == URI_FALSE
    {
        uriPreventLeakageAfterCopyW(destUri, revertMask, memory);
        return URI_ERROR_MALLOC;
    }
    (*destUri).absolutePath = (*sourceUri).absolutePath;
    (*destUri).owner = URI_TRUE as UriBool;
    (*destUri).reserved = NULL_0;
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriCopyUriW(
    mut destUri: *mut UriUriW,
    mut sourceUri: *const UriUriW,
) -> ::core::ffi::c_int {
    return uriCopyUriMmW(
        destUri,
        sourceUri,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
