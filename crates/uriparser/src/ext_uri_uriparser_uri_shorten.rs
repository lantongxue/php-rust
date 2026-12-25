extern "C" {
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn uriFreeUriMembersMmA(
        uri: *mut UriUriA,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriFreeUriMembersMmW(
        uri: *mut UriUriW,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    static uriConstPwdA: *const ::core::ffi::c_char;
    static uriConstParentA: *const ::core::ffi::c_char;
    fn uriResetUriA(uri: *mut UriUriA);
    fn uriRangeEqualsA(a: *const UriTextRangeA, b: *const UriTextRangeA) -> bool;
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
    static uriConstPwdW: *const wchar_t;
    static uriConstParentW: *const wchar_t;
    fn uriResetUriW(uri: *mut UriUriW);
    fn uriRangeEqualsW(a: *const UriTextRangeW, b: *const UriTextRangeW) -> bool;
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
pub const URI_ERROR_NULL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const URI_ERROR_MALLOC: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const URI_ERROR_MEMORY_MANAGER_INCOMPLETE: ::core::ffi::c_int = 10
    as ::core::ffi::c_int;
pub const URI_ERROR_REMOVEBASE_REL_BASE: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const URI_ERROR_REMOVEBASE_REL_SOURCE: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn uriAppendSegmentA(
    mut uri: *mut UriUriA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let mut segment: *mut UriPathSegmentA = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        (1 as size_t).wrapping_mul(::core::mem::size_of::<UriPathSegmentA>() as size_t),
    ) as *mut UriPathSegmentA;
    if php_zend_type_core::ptr_is_absent(segment.is_null()) {
        return URI_FALSE;
    }
    (*segment).next = ::core::ptr::null_mut::<UriPathSegmentStructA>();
    (*segment).text.first = first;
    (*segment).text.afterLast = afterLast;
    if php_zend_type_core::ptr_is_absent((*uri).pathTail.is_null()) {
        (*uri).pathHead = segment;
    } else {
        (*(*uri).pathTail).next = segment as *mut UriPathSegmentStructA;
    }
    (*uri).pathTail = segment;
    return URI_TRUE;
}
#[inline]
unsafe extern "C" fn uriEqualsAuthorityA(
    mut first: *const UriUriA,
    mut second: *const UriUriA,
) -> UriBool {
    if php_zend_type_core::ptr_is_present((*first).hostData.ip4.is_null()) {
        return if php_zend_type_core::ptr_is_present((*second).hostData.ip4.is_null())
            && memcmp(
                &raw mut (*(*first).hostData.ip4).data as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_void,
                &raw mut (*(*second).hostData.ip4).data as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_void,
                4 as size_t,
            ) == 0
        {
            URI_TRUE
        } else {
            URI_FALSE
        };
    }
    if php_zend_type_core::ptr_is_present((*first).hostData.ip6.is_null()) {
        return if php_zend_type_core::ptr_is_present((*second).hostData.ip6.is_null())
            && memcmp(
                &raw mut (*(*first).hostData.ip6).data as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_void,
                &raw mut (*(*second).hostData.ip6).data as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_void,
                16 as size_t,
            ) == 0
        {
            URI_TRUE
        } else {
            URI_FALSE
        };
    }
    if php_zend_type_core::ptr_is_present((*first).hostData.ipFuture.first.is_null()) {
        return if php_zend_type_core::ptr_is_present((*second).hostData.ipFuture.first.is_null())
            && uriRangeEqualsA(
                &raw const (*first).hostData.ipFuture,
                &raw const (*second).hostData.ipFuture,
            ) as ::core::ffi::c_int != 0
        {
            URI_TRUE
        } else {
            URI_FALSE
        };
    }
    return if uriRangeEqualsA(
        &raw const (*first).hostText,
        &raw const (*second).hostText,
    ) as ::core::ffi::c_int != 0
    {
        URI_TRUE
    } else {
        URI_FALSE
    };
}
unsafe extern "C" fn uriRemoveBaseUriImplA(
    mut dest: *mut UriUriA,
    mut absSource: *const UriUriA,
    mut absBase: *const UriUriA,
    mut domainRootMode: UriBool,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(dest.is_null()) {
        return URI_ERROR_NULL;
    }
    uriResetUriA(dest);
    if php_zend_type_core::ptr_is_absent(absSource.is_null()) || php_zend_type_core::ptr_is_absent(absBase.is_null()) {
        return URI_ERROR_NULL;
    }
    if php_zend_type_core::ptr_is_absent((*absBase).scheme.first.is_null()) {
        return URI_ERROR_REMOVEBASE_REL_BASE;
    }
    if php_zend_type_core::ptr_is_absent((*absSource).scheme.first.is_null()) {
        return URI_ERROR_REMOVEBASE_REL_SOURCE;
    }
    if !uriRangeEqualsA(&raw const (*absSource).scheme, &raw const (*absBase).scheme) {
        (*dest).scheme = (*absSource).scheme;
        if uriCopyAuthorityA(dest, absSource, memory) == 0 {
            return URI_ERROR_MALLOC;
        }
        if uriCopyPathA(dest, absSource, memory) == 0 {
            return URI_ERROR_MALLOC;
        }
    } else if uriEqualsAuthorityA(absSource, absBase) == 0 {
        if uriCopyAuthorityA(dest, absSource, memory) == 0 {
            return URI_ERROR_MALLOC;
        }
        if uriCopyPathA(dest, absSource, memory) == 0 {
            return URI_ERROR_MALLOC;
        }
    } else if domainRootMode == URI_TRUE {
        if uriCopyPathA(dest, absSource, memory) == 0 {
            return URI_ERROR_MALLOC;
        }
        (*dest).absolutePath = URI_TRUE as UriBool;
        if uriFixAmbiguityA(dest, memory) == 0 {
            return URI_ERROR_MALLOC;
        }
    } else {
        let mut sourceSeg: *const UriPathSegmentA = (*absSource).pathHead;
        let mut baseSeg: *const UriPathSegmentA = (*absBase).pathHead;
        let mut pathNaked: UriBool = URI_TRUE;
        (*dest).absolutePath = URI_FALSE as UriBool;
        while php_zend_type_core::ptr_is_present(sourceSeg.is_null()) && php_zend_type_core::ptr_is_present(baseSeg.is_null())
            && uriRangeEqualsA(&raw const (*sourceSeg).text, &raw const (*baseSeg).text)
                as ::core::ffi::c_int != 0
            && !((*sourceSeg).text.first == (*sourceSeg).text.afterLast
                && ((*sourceSeg).next == NULL as *mut UriPathSegmentStructA)
                    as ::core::ffi::c_int
                    != ((*baseSeg).next == NULL as *mut UriPathSegmentStructA)
                        as ::core::ffi::c_int)
        {
            sourceSeg = (*sourceSeg).next;
            baseSeg = (*baseSeg).next;
        }
        while php_zend_type_core::ptr_is_present(baseSeg.is_null()) && php_zend_type_core::ptr_is_present((*baseSeg).next.is_null()) {
            baseSeg = (*baseSeg).next;
            if uriAppendSegmentA(
                dest,
                uriConstParentA,
                uriConstParentA.offset(2 as ::core::ffi::c_int as isize),
                memory,
            ) == 0
            {
                return URI_ERROR_MALLOC;
            }
            pathNaked = URI_FALSE as UriBool;
        }
        while php_zend_type_core::ptr_is_present(sourceSeg.is_null()) {
            if pathNaked == URI_TRUE {
                let mut containsColon: UriBool = URI_FALSE;
                let mut ch: *const ::core::ffi::c_char = (*sourceSeg).text.first;
                while ch < (*sourceSeg).text.afterLast {
                    if *ch as ::core::ffi::c_int == ':' as i32 {
                        containsColon = URI_TRUE as UriBool;
                        break;
                    } else {
                        ch = ch.offset(1);
                    }
                }
                if php_zend_type_core::value_is_nonzero(containsColon) {
                    if uriAppendSegmentA(
                        dest,
                        uriConstPwdA,
                        uriConstPwdA.offset(1 as ::core::ffi::c_int as isize),
                        memory,
                    ) == 0
                    {
                        return URI_ERROR_MALLOC;
                    }
                } else if (*sourceSeg).text.first == (*sourceSeg).text.afterLast {
                    if uriAppendSegmentA(
                        dest,
                        uriConstPwdA,
                        uriConstPwdA.offset(1 as ::core::ffi::c_int as isize),
                        memory,
                    ) == 0
                    {
                        return URI_ERROR_MALLOC;
                    }
                }
            }
            if uriAppendSegmentA(
                dest,
                (*sourceSeg).text.first,
                (*sourceSeg).text.afterLast,
                memory,
            ) == 0
            {
                return URI_ERROR_MALLOC;
            }
            pathNaked = URI_FALSE as UriBool;
            sourceSeg = (*sourceSeg).next;
        }
    }
    (*dest).query = (*absSource).query;
    (*dest).fragment = (*absSource).fragment;
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriRemoveBaseUriA(
    mut dest: *mut UriUriA,
    mut absSource: *const UriUriA,
    mut absBase: *const UriUriA,
    mut domainRootMode: UriBool,
) -> ::core::ffi::c_int {
    return uriRemoveBaseUriMmA(
        dest,
        absSource,
        absBase,
        domainRootMode,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriRemoveBaseUriMmA(
    mut dest: *mut UriUriA,
    mut absSource: *const UriUriA,
    mut absBase: *const UriUriA,
    mut domainRootMode: UriBool,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    let mut res: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    res = uriRemoveBaseUriImplA(dest, absSource, absBase, domainRootMode, memory);
    if res != URI_SUCCESS && php_zend_type_core::ptr_is_present(dest.is_null()) {
        uriFreeUriMembersMmA(dest, memory);
    }
    return res;
}
#[inline]
unsafe extern "C" fn uriAppendSegmentW(
    mut uri: *mut UriUriW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let mut segment: *mut UriPathSegmentW = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(
        memory as *mut UriMemoryManagerStruct,
        (1 as size_t).wrapping_mul(::core::mem::size_of::<UriPathSegmentW>() as size_t),
    ) as *mut UriPathSegmentW;
    if php_zend_type_core::ptr_is_absent(segment.is_null()) {
        return URI_FALSE;
    }
    (*segment).next = ::core::ptr::null_mut::<UriPathSegmentStructW>();
    (*segment).text.first = first;
    (*segment).text.afterLast = afterLast;
    if php_zend_type_core::ptr_is_absent((*uri).pathTail.is_null()) {
        (*uri).pathHead = segment;
    } else {
        (*(*uri).pathTail).next = segment as *mut UriPathSegmentStructW;
    }
    (*uri).pathTail = segment;
    return URI_TRUE;
}
#[inline]
unsafe extern "C" fn uriEqualsAuthorityW(
    mut first: *const UriUriW,
    mut second: *const UriUriW,
) -> UriBool {
    if php_zend_type_core::ptr_is_present((*first).hostData.ip4.is_null()) {
        return if php_zend_type_core::ptr_is_present((*second).hostData.ip4.is_null())
            && memcmp(
                &raw mut (*(*first).hostData.ip4).data as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_void,
                &raw mut (*(*second).hostData.ip4).data as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_void,
                4 as size_t,
            ) == 0
        {
            URI_TRUE
        } else {
            URI_FALSE
        };
    }
    if php_zend_type_core::ptr_is_present((*first).hostData.ip6.is_null()) {
        return if php_zend_type_core::ptr_is_present((*second).hostData.ip6.is_null())
            && memcmp(
                &raw mut (*(*first).hostData.ip6).data as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_void,
                &raw mut (*(*second).hostData.ip6).data as *mut ::core::ffi::c_uchar
                    as *const ::core::ffi::c_void,
                16 as size_t,
            ) == 0
        {
            URI_TRUE
        } else {
            URI_FALSE
        };
    }
    if php_zend_type_core::ptr_is_present((*first).hostData.ipFuture.first.is_null()) {
        return if php_zend_type_core::ptr_is_present((*second).hostData.ipFuture.first.is_null())
            && uriRangeEqualsW(
                &raw const (*first).hostData.ipFuture,
                &raw const (*second).hostData.ipFuture,
            ) as ::core::ffi::c_int != 0
        {
            URI_TRUE
        } else {
            URI_FALSE
        };
    }
    return if uriRangeEqualsW(
        &raw const (*first).hostText,
        &raw const (*second).hostText,
    ) as ::core::ffi::c_int != 0
    {
        URI_TRUE
    } else {
        URI_FALSE
    };
}
unsafe extern "C" fn uriRemoveBaseUriImplW(
    mut dest: *mut UriUriW,
    mut absSource: *const UriUriW,
    mut absBase: *const UriUriW,
    mut domainRootMode: UriBool,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_absent(dest.is_null()) {
        return URI_ERROR_NULL;
    }
    uriResetUriW(dest);
    if php_zend_type_core::ptr_is_absent(absSource.is_null()) || php_zend_type_core::ptr_is_absent(absBase.is_null()) {
        return URI_ERROR_NULL;
    }
    if php_zend_type_core::ptr_is_absent((*absBase).scheme.first.is_null()) {
        return URI_ERROR_REMOVEBASE_REL_BASE;
    }
    if php_zend_type_core::ptr_is_absent((*absSource).scheme.first.is_null()) {
        return URI_ERROR_REMOVEBASE_REL_SOURCE;
    }
    if !uriRangeEqualsW(&raw const (*absSource).scheme, &raw const (*absBase).scheme) {
        (*dest).scheme = (*absSource).scheme;
        if uriCopyAuthorityW(dest, absSource, memory) == 0 {
            return URI_ERROR_MALLOC;
        }
        if uriCopyPathW(dest, absSource, memory) == 0 {
            return URI_ERROR_MALLOC;
        }
    } else if uriEqualsAuthorityW(absSource, absBase) == 0 {
        if uriCopyAuthorityW(dest, absSource, memory) == 0 {
            return URI_ERROR_MALLOC;
        }
        if uriCopyPathW(dest, absSource, memory) == 0 {
            return URI_ERROR_MALLOC;
        }
    } else if domainRootMode == URI_TRUE {
        if uriCopyPathW(dest, absSource, memory) == 0 {
            return URI_ERROR_MALLOC;
        }
        (*dest).absolutePath = URI_TRUE as UriBool;
        if uriFixAmbiguityW(dest, memory) == 0 {
            return URI_ERROR_MALLOC;
        }
    } else {
        let mut sourceSeg: *const UriPathSegmentW = (*absSource).pathHead;
        let mut baseSeg: *const UriPathSegmentW = (*absBase).pathHead;
        let mut pathNaked: UriBool = URI_TRUE;
        (*dest).absolutePath = URI_FALSE as UriBool;
        while php_zend_type_core::ptr_is_present(sourceSeg.is_null()) && php_zend_type_core::ptr_is_present(baseSeg.is_null())
            && uriRangeEqualsW(&raw const (*sourceSeg).text, &raw const (*baseSeg).text)
                as ::core::ffi::c_int != 0
            && !((*sourceSeg).text.first == (*sourceSeg).text.afterLast
                && ((*sourceSeg).next == NULL_0 as *mut UriPathSegmentStructW)
                    as ::core::ffi::c_int
                    != ((*baseSeg).next == NULL_0 as *mut UriPathSegmentStructW)
                        as ::core::ffi::c_int)
        {
            sourceSeg = (*sourceSeg).next;
            baseSeg = (*baseSeg).next;
        }
        while php_zend_type_core::ptr_is_present(baseSeg.is_null()) && php_zend_type_core::ptr_is_present((*baseSeg).next.is_null()) {
            baseSeg = (*baseSeg).next;
            if uriAppendSegmentW(
                dest,
                uriConstParentW,
                uriConstParentW.offset(2 as ::core::ffi::c_int as isize),
                memory,
            ) == 0
            {
                return URI_ERROR_MALLOC;
            }
            pathNaked = URI_FALSE as UriBool;
        }
        while php_zend_type_core::ptr_is_present(sourceSeg.is_null()) {
            if pathNaked == URI_TRUE {
                let mut containsColon: UriBool = URI_FALSE;
                let mut ch: *const wchar_t = (*sourceSeg).text.first;
                while ch < (*sourceSeg).text.afterLast {
                    if *ch == ':' as i32 {
                        containsColon = URI_TRUE as UriBool;
                        break;
                    } else {
                        ch = ch.offset(1);
                    }
                }
                if php_zend_type_core::value_is_nonzero(containsColon) {
                    if uriAppendSegmentW(
                        dest,
                        uriConstPwdW,
                        uriConstPwdW.offset(1 as ::core::ffi::c_int as isize),
                        memory,
                    ) == 0
                    {
                        return URI_ERROR_MALLOC;
                    }
                } else if (*sourceSeg).text.first == (*sourceSeg).text.afterLast {
                    if uriAppendSegmentW(
                        dest,
                        uriConstPwdW,
                        uriConstPwdW.offset(1 as ::core::ffi::c_int as isize),
                        memory,
                    ) == 0
                    {
                        return URI_ERROR_MALLOC;
                    }
                }
            }
            if uriAppendSegmentW(
                dest,
                (*sourceSeg).text.first,
                (*sourceSeg).text.afterLast,
                memory,
            ) == 0
            {
                return URI_ERROR_MALLOC;
            }
            pathNaked = URI_FALSE as UriBool;
            sourceSeg = (*sourceSeg).next;
        }
    }
    (*dest).query = (*absSource).query;
    (*dest).fragment = (*absSource).fragment;
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriRemoveBaseUriW(
    mut dest: *mut UriUriW,
    mut absSource: *const UriUriW,
    mut absBase: *const UriUriW,
    mut domainRootMode: UriBool,
) -> ::core::ffi::c_int {
    return uriRemoveBaseUriMmW(
        dest,
        absSource,
        absBase,
        domainRootMode,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriRemoveBaseUriMmW(
    mut dest: *mut UriUriW,
    mut absSource: *const UriUriW,
    mut absBase: *const UriUriW,
    mut domainRootMode: UriBool,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    let mut res: ::core::ffi::c_int = 0;
    if php_zend_type_core::ptr_is_absent(memory.is_null()) {
        memory = &raw mut defaultMemoryManager;
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    res = uriRemoveBaseUriImplW(dest, absSource, absBase, domainRootMode, memory);
    if res != URI_SUCCESS && php_zend_type_core::ptr_is_present(dest.is_null()) {
        uriFreeUriMembersMmW(dest, memory);
    }
    return res;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
