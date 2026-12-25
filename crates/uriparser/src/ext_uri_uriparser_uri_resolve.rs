extern "C" {
    fn uriHasHostA(uri: *const UriUriA) -> UriBool;
    fn uriFreeUriMembersMmA(
        uri: *mut UriUriA,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriHasHostW(uri: *const UriUriW) -> UriBool;
    fn uriFreeUriMembersMmW(
        uri: *mut UriUriW,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    static uriSafeToPointToA: *const ::core::ffi::c_char;
    fn uriResetUriA(uri: *mut UriUriA);
    fn uriRangeEqualsA(a: *const UriTextRangeA, b: *const UriTextRangeA) -> bool;
    fn uriRemoveDotSegmentsAbsoluteA(
        uri: *mut UriUriA,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    fn uriCopyPathA(
        dest: *mut UriUriA,
        source: *const UriUriA,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    fn uriCopyAuthorityA(
        dest: *mut UriUriA,
        source: *const UriUriA,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    fn uriFixAmbiguityA(uri: *mut UriUriA, memory: *mut UriMemoryManager) -> UriBool;
    fn uriFixEmptyTrailSegmentA(uri: *mut UriUriA, memory: *mut UriMemoryManager);
    static uriSafeToPointToW: *const wchar_t;
    fn uriResetUriW(uri: *mut UriUriW);
    fn uriRangeEqualsW(a: *const UriTextRangeW, b: *const UriTextRangeW) -> bool;
    fn uriRemoveDotSegmentsAbsoluteW(
        uri: *mut UriUriW,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    fn uriCopyPathW(
        dest: *mut UriUriW,
        source: *const UriUriW,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    fn uriCopyAuthorityW(
        dest: *mut UriUriW,
        source: *const UriUriW,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    fn uriFixAmbiguityW(uri: *mut UriUriW, memory: *mut UriMemoryManager) -> UriBool;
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
pub type UriResolutionOptionsEnum = ::core::ffi::c_uint;
pub const URI_RESOLVE_IDENTICAL_SCHEME_COMPAT: UriResolutionOptionsEnum = 1;
pub const URI_RESOLVE_STRICTLY: UriResolutionOptionsEnum = 0;
pub type UriResolutionOptions = UriResolutionOptionsEnum;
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
pub const URI_ERROR_ADDBASE_REL_BASE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn uriMergePathA(
    mut absWork: *mut UriUriA,
    mut relAppend: *const UriUriA,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let mut sourceWalker: *mut UriPathSegmentA = ::core::ptr::null_mut::<
        UriPathSegmentA,
    >();
    let mut destPrev: *mut UriPathSegmentA = ::core::ptr::null_mut::<UriPathSegmentA>();
    if php_zend_type_core::ptr_is_absent((*relAppend).pathHead.is_null()) {
        return URI_TRUE;
    }
    if php_zend_type_core::ptr_is_absent((*absWork).pathHead.is_null()) {
        let dup: *mut UriPathSegmentA = (*memory)
            .malloc
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            ::core::mem::size_of::<UriPathSegmentA>() as size_t,
        ) as *mut UriPathSegmentA;
        if php_zend_type_core::ptr_is_absent(dup.is_null()) {
            return URI_FALSE;
        }
        (*dup).next = ::core::ptr::null_mut::<UriPathSegmentStructA>();
        (*absWork).pathHead = dup;
        (*absWork).pathTail = dup;
    }
    (*(*absWork).pathTail).text.first = (*(*relAppend).pathHead).text.first;
    (*(*absWork).pathTail).text.afterLast = (*(*relAppend).pathHead).text.afterLast;
    sourceWalker = (*(*relAppend).pathHead).next as *mut UriPathSegmentA;
    if php_zend_type_core::ptr_is_absent(sourceWalker.is_null()) {
        return URI_TRUE;
    }
    destPrev = (*absWork).pathTail;
    loop {
        let dup_0: *mut UriPathSegmentA = (*memory)
            .malloc
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            ::core::mem::size_of::<UriPathSegmentA>() as size_t,
        ) as *mut UriPathSegmentA;
        if php_zend_type_core::ptr_is_absent(dup_0.is_null()) {
            (*destPrev).next = ::core::ptr::null_mut::<UriPathSegmentStructA>();
            (*absWork).pathTail = destPrev;
            return URI_FALSE;
        }
        (*dup_0).text = (*sourceWalker).text;
        (*destPrev).next = dup_0 as *mut UriPathSegmentStructA;
        if php_zend_type_core::ptr_is_absent((*sourceWalker).next.is_null()) {
            (*absWork).pathTail = dup_0;
            (*(*absWork).pathTail).next = ::core::ptr::null_mut::<
                UriPathSegmentStructA,
            >();
            break;
        } else {
            destPrev = dup_0;
            sourceWalker = (*sourceWalker).next as *mut UriPathSegmentA;
        }
    }
    return URI_TRUE;
}
unsafe extern "C" fn uriResolveAbsolutePathFlagA(
    mut absWork: *mut UriUriA,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(absWork.is_null()) {
        return URI_ERROR_NULL;
    }
    if uriHasHostA(absWork) != 0 && php_zend_type_core::value_is_nonzero((*absWork).absolutePath) {
        if php_zend_type_core::ptr_is_absent((*absWork).pathHead.is_null()) {
            let segment: *mut UriPathSegmentA = (*memory)
                .malloc
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                ::core::mem::size_of::<UriPathSegmentA>() as size_t,
            ) as *mut UriPathSegmentA;
            if php_zend_type_core::ptr_is_absent(segment.is_null()) {
                return URI_ERROR_MALLOC;
            }
            (*segment).text.first = uriSafeToPointToA;
            (*segment).text.afterLast = uriSafeToPointToA;
            (*segment).next = ::core::ptr::null_mut::<UriPathSegmentStructA>();
            (*absWork).pathHead = segment;
            (*absWork).pathTail = segment;
        }
        (*absWork).absolutePath = URI_FALSE as UriBool;
    }
    return URI_SUCCESS;
}
unsafe extern "C" fn uriAddBaseUriImplA(
    mut absDest: *mut UriUriA,
    mut relSource: *const UriUriA,
    mut absBase: *const UriUriA,
    mut options: UriResolutionOptions,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    let mut relSourceHasScheme: UriBool = 0;
    if php_zend_type_core::ptr_is_absent(absDest.is_null()) {
        return URI_ERROR_NULL;
    }
    uriResetUriA(absDest);
    if php_zend_type_core::ptr_is_absent(relSource.is_null()) || php_zend_type_core::ptr_is_absent(absBase.is_null()) {
        return URI_ERROR_NULL;
    }
    if php_zend_type_core::ptr_is_absent((*absBase).scheme.first.is_null()) {
        return URI_ERROR_ADDBASE_REL_BASE;
    }
    relSourceHasScheme = (if php_zend_type_core::ptr_is_present((*relSource).scheme.first.is_null()) {
        URI_TRUE
    } else {
        URI_FALSE
    }) as UriBool;
    if options as ::core::ffi::c_uint
        & URI_RESOLVE_IDENTICAL_SCHEME_COMPAT as ::core::ffi::c_int
            as ::core::ffi::c_uint != 0 && php_zend_type_core::ptr_is_present((*absBase).scheme.first.is_null())
        && php_zend_type_core::ptr_is_present((*relSource).scheme.first.is_null())
        && uriRangeEqualsA(&raw const (*absBase).scheme, &raw const (*relSource).scheme)
            as ::core::ffi::c_int != 0
    {
        relSourceHasScheme = URI_FALSE as UriBool;
    }
    if php_zend_type_core::value_is_nonzero(relSourceHasScheme) {
        (*absDest).scheme = (*relSource).scheme;
        if uriCopyAuthorityA(absDest, relSource, memory) == 0 {
            return URI_ERROR_MALLOC;
        }
        if uriCopyPathA(absDest, relSource, memory) == 0 {
            return URI_ERROR_MALLOC;
        }
        if uriRemoveDotSegmentsAbsoluteA(absDest, memory) == 0 {
            return URI_ERROR_MALLOC;
        }
        (*absDest).query = (*relSource).query;
    } else {
        if uriHasHostA(relSource) != 0 {
            if uriCopyAuthorityA(absDest, relSource, memory) == 0 {
                return URI_ERROR_MALLOC;
            }
            if uriCopyPathA(absDest, relSource, memory) == 0 {
                return URI_ERROR_MALLOC;
            }
            if uriRemoveDotSegmentsAbsoluteA(absDest, memory) == 0 {
                return URI_ERROR_MALLOC;
            }
            (*absDest).query = (*relSource).query;
        } else {
            if uriCopyAuthorityA(absDest, absBase, memory) == 0 {
                return URI_ERROR_MALLOC;
            }
            if php_zend_type_core::ptr_is_absent((*relSource).pathHead.is_null()) && php_zend_type_core::value_is_zero((*relSource).absolutePath) {
                if uriCopyPathA(absDest, absBase, memory) == 0 {
                    return URI_ERROR_MALLOC;
                }
                if php_zend_type_core::ptr_is_present((*relSource).query.first.is_null()) {
                    (*absDest).query = (*relSource).query;
                } else {
                    (*absDest).query = (*absBase).query;
                }
            } else {
                if php_zend_type_core::value_is_nonzero((*relSource).absolutePath) {
                    let mut res: ::core::ffi::c_int = 0;
                    if uriCopyPathA(absDest, relSource, memory) == 0 {
                        return URI_ERROR_MALLOC;
                    }
                    res = uriResolveAbsolutePathFlagA(absDest, memory);
                    if res != URI_SUCCESS {
                        return res;
                    }
                    if uriRemoveDotSegmentsAbsoluteA(absDest, memory) == 0 {
                        return URI_ERROR_MALLOC;
                    }
                } else {
                    if uriCopyPathA(absDest, absBase, memory) == 0 {
                        return URI_ERROR_MALLOC;
                    }
                    if uriMergePathA(absDest, relSource, memory) == 0 {
                        return URI_ERROR_MALLOC;
                    }
                    if uriRemoveDotSegmentsAbsoluteA(absDest, memory) == 0 {
                        return URI_ERROR_MALLOC;
                    }
                    if uriFixAmbiguityA(absDest, memory) == 0 {
                        return URI_ERROR_MALLOC;
                    }
                }
                (*absDest).query = (*relSource).query;
            }
            uriFixEmptyTrailSegmentA(absDest, memory);
        }
        (*absDest).scheme = (*absBase).scheme;
    }
    (*absDest).fragment = (*relSource).fragment;
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriAddBaseUriA(
    mut absDest: *mut UriUriA,
    mut relSource: *const UriUriA,
    mut absBase: *const UriUriA,
) -> ::core::ffi::c_int {
    let options: UriResolutionOptions = URI_RESOLVE_STRICTLY;
    return uriAddBaseUriExA(absDest, relSource, absBase, options);
}
#[no_mangle]
pub unsafe extern "C" fn uriAddBaseUriExA(
    mut absDest: *mut UriUriA,
    mut relSource: *const UriUriA,
    mut absBase: *const UriUriA,
    mut options: UriResolutionOptions,
) -> ::core::ffi::c_int {
    return uriAddBaseUriExMmA(
        absDest,
        relSource,
        absBase,
        options,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriAddBaseUriExMmA(
    mut absDest: *mut UriUriA,
    mut relSource: *const UriUriA,
    mut absBase: *const UriUriA,
    mut options: UriResolutionOptions,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    let mut res: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    res = uriAddBaseUriImplA(absDest, relSource, absBase, options, memory);
    if res != URI_SUCCESS && php_zend_type_core::ptr_is_present(absDest.is_null()) {
        uriFreeUriMembersMmA(absDest, memory);
    }
    return res;
}
#[inline]
unsafe extern "C" fn uriMergePathW(
    mut absWork: *mut UriUriW,
    mut relAppend: *const UriUriW,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let mut sourceWalker: *mut UriPathSegmentW = ::core::ptr::null_mut::<
        UriPathSegmentW,
    >();
    let mut destPrev: *mut UriPathSegmentW = ::core::ptr::null_mut::<UriPathSegmentW>();
    if php_zend_type_core::ptr_is_absent((*relAppend).pathHead.is_null()) {
        return URI_TRUE;
    }
    if php_zend_type_core::ptr_is_absent((*absWork).pathHead.is_null()) {
        let dup: *mut UriPathSegmentW = (*memory)
            .malloc
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            ::core::mem::size_of::<UriPathSegmentW>() as size_t,
        ) as *mut UriPathSegmentW;
        if php_zend_type_core::ptr_is_absent(dup.is_null()) {
            return URI_FALSE;
        }
        (*dup).next = ::core::ptr::null_mut::<UriPathSegmentStructW>();
        (*absWork).pathHead = dup;
        (*absWork).pathTail = dup;
    }
    (*(*absWork).pathTail).text.first = (*(*relAppend).pathHead).text.first;
    (*(*absWork).pathTail).text.afterLast = (*(*relAppend).pathHead).text.afterLast;
    sourceWalker = (*(*relAppend).pathHead).next as *mut UriPathSegmentW;
    if php_zend_type_core::ptr_is_absent(sourceWalker.is_null()) {
        return URI_TRUE;
    }
    destPrev = (*absWork).pathTail;
    loop {
        let dup_0: *mut UriPathSegmentW = (*memory)
            .malloc
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            ::core::mem::size_of::<UriPathSegmentW>() as size_t,
        ) as *mut UriPathSegmentW;
        if php_zend_type_core::ptr_is_absent(dup_0.is_null()) {
            (*destPrev).next = ::core::ptr::null_mut::<UriPathSegmentStructW>();
            (*absWork).pathTail = destPrev;
            return URI_FALSE;
        }
        (*dup_0).text = (*sourceWalker).text;
        (*destPrev).next = dup_0 as *mut UriPathSegmentStructW;
        if php_zend_type_core::ptr_is_absent((*sourceWalker).next.is_null()) {
            (*absWork).pathTail = dup_0;
            (*(*absWork).pathTail).next = ::core::ptr::null_mut::<
                UriPathSegmentStructW,
            >();
            break;
        } else {
            destPrev = dup_0;
            sourceWalker = (*sourceWalker).next as *mut UriPathSegmentW;
        }
    }
    return URI_TRUE;
}
unsafe extern "C" fn uriResolveAbsolutePathFlagW(
    mut absWork: *mut UriUriW,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(absWork.is_null()) {
        return URI_ERROR_NULL;
    }
    if uriHasHostW(absWork) != 0 && php_zend_type_core::value_is_nonzero((*absWork).absolutePath) {
        if php_zend_type_core::ptr_is_absent((*absWork).pathHead.is_null()) {
            let segment: *mut UriPathSegmentW = (*memory)
                .malloc
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                ::core::mem::size_of::<UriPathSegmentW>() as size_t,
            ) as *mut UriPathSegmentW;
            if php_zend_type_core::ptr_is_absent(segment.is_null()) {
                return URI_ERROR_MALLOC;
            }
            (*segment).text.first = uriSafeToPointToW;
            (*segment).text.afterLast = uriSafeToPointToW;
            (*segment).next = ::core::ptr::null_mut::<UriPathSegmentStructW>();
            (*absWork).pathHead = segment;
            (*absWork).pathTail = segment;
        }
        (*absWork).absolutePath = URI_FALSE as UriBool;
    }
    return URI_SUCCESS;
}
unsafe extern "C" fn uriAddBaseUriImplW(
    mut absDest: *mut UriUriW,
    mut relSource: *const UriUriW,
    mut absBase: *const UriUriW,
    mut options: UriResolutionOptions,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    let mut relSourceHasScheme: UriBool = 0;
    if php_zend_type_core::ptr_is_absent(absDest.is_null()) {
        return URI_ERROR_NULL;
    }
    uriResetUriW(absDest);
    if php_zend_type_core::ptr_is_absent(relSource.is_null()) || php_zend_type_core::ptr_is_absent(absBase.is_null()) {
        return URI_ERROR_NULL;
    }
    if php_zend_type_core::ptr_is_absent((*absBase).scheme.first.is_null()) {
        return URI_ERROR_ADDBASE_REL_BASE;
    }
    relSourceHasScheme = (if php_zend_type_core::ptr_is_present((*relSource).scheme.first.is_null()) {
        URI_TRUE
    } else {
        URI_FALSE
    }) as UriBool;
    if options as ::core::ffi::c_uint
        & URI_RESOLVE_IDENTICAL_SCHEME_COMPAT as ::core::ffi::c_int
            as ::core::ffi::c_uint != 0 && php_zend_type_core::ptr_is_present((*absBase).scheme.first.is_null())
        && php_zend_type_core::ptr_is_present((*relSource).scheme.first.is_null())
        && uriRangeEqualsW(&raw const (*absBase).scheme, &raw const (*relSource).scheme)
            as ::core::ffi::c_int != 0
    {
        relSourceHasScheme = URI_FALSE as UriBool;
    }
    if php_zend_type_core::value_is_nonzero(relSourceHasScheme) {
        (*absDest).scheme = (*relSource).scheme;
        if uriCopyAuthorityW(absDest, relSource, memory) == 0 {
            return URI_ERROR_MALLOC;
        }
        if uriCopyPathW(absDest, relSource, memory) == 0 {
            return URI_ERROR_MALLOC;
        }
        if uriRemoveDotSegmentsAbsoluteW(absDest, memory) == 0 {
            return URI_ERROR_MALLOC;
        }
        (*absDest).query = (*relSource).query;
    } else {
        if uriHasHostW(relSource) != 0 {
            if uriCopyAuthorityW(absDest, relSource, memory) == 0 {
                return URI_ERROR_MALLOC;
            }
            if uriCopyPathW(absDest, relSource, memory) == 0 {
                return URI_ERROR_MALLOC;
            }
            if uriRemoveDotSegmentsAbsoluteW(absDest, memory) == 0 {
                return URI_ERROR_MALLOC;
            }
            (*absDest).query = (*relSource).query;
        } else {
            if uriCopyAuthorityW(absDest, absBase, memory) == 0 {
                return URI_ERROR_MALLOC;
            }
            if php_zend_type_core::ptr_is_absent((*relSource).pathHead.is_null()) && php_zend_type_core::value_is_zero((*relSource).absolutePath) {
                if uriCopyPathW(absDest, absBase, memory) == 0 {
                    return URI_ERROR_MALLOC;
                }
                if php_zend_type_core::ptr_is_present((*relSource).query.first.is_null()) {
                    (*absDest).query = (*relSource).query;
                } else {
                    (*absDest).query = (*absBase).query;
                }
            } else {
                if php_zend_type_core::value_is_nonzero((*relSource).absolutePath) {
                    let mut res: ::core::ffi::c_int = 0;
                    if uriCopyPathW(absDest, relSource, memory) == 0 {
                        return URI_ERROR_MALLOC;
                    }
                    res = uriResolveAbsolutePathFlagW(absDest, memory);
                    if res != URI_SUCCESS {
                        return res;
                    }
                    if uriRemoveDotSegmentsAbsoluteW(absDest, memory) == 0 {
                        return URI_ERROR_MALLOC;
                    }
                } else {
                    if uriCopyPathW(absDest, absBase, memory) == 0 {
                        return URI_ERROR_MALLOC;
                    }
                    if uriMergePathW(absDest, relSource, memory) == 0 {
                        return URI_ERROR_MALLOC;
                    }
                    if uriRemoveDotSegmentsAbsoluteW(absDest, memory) == 0 {
                        return URI_ERROR_MALLOC;
                    }
                    if uriFixAmbiguityW(absDest, memory) == 0 {
                        return URI_ERROR_MALLOC;
                    }
                }
                (*absDest).query = (*relSource).query;
            }
            uriFixEmptyTrailSegmentW(absDest, memory);
        }
        (*absDest).scheme = (*absBase).scheme;
    }
    (*absDest).fragment = (*relSource).fragment;
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriAddBaseUriW(
    mut absDest: *mut UriUriW,
    mut relSource: *const UriUriW,
    mut absBase: *const UriUriW,
) -> ::core::ffi::c_int {
    let options: UriResolutionOptions = URI_RESOLVE_STRICTLY;
    return uriAddBaseUriExW(absDest, relSource, absBase, options);
}
#[no_mangle]
pub unsafe extern "C" fn uriAddBaseUriExW(
    mut absDest: *mut UriUriW,
    mut relSource: *const UriUriW,
    mut absBase: *const UriUriW,
    mut options: UriResolutionOptions,
) -> ::core::ffi::c_int {
    return uriAddBaseUriExMmW(
        absDest,
        relSource,
        absBase,
        options,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriAddBaseUriExMmW(
    mut absDest: *mut UriUriW,
    mut relSource: *const UriUriW,
    mut absBase: *const UriUriW,
    mut options: UriResolutionOptions,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    let mut res: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    res = uriAddBaseUriImplW(absDest, relSource, absBase, options, memory);
    if res != URI_SUCCESS && php_zend_type_core::ptr_is_present(absDest.is_null()) {
        uriFreeUriMembersMmW(absDest, memory);
    }
    return res;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
