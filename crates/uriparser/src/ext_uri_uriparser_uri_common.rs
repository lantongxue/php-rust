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
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn wcsncmp(
        __s1: *const wchar_t,
        __s2: *const wchar_t,
        __n: size_t,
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
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const SIZE_MAX: usize = usize::MAX;
#[no_mangle]
pub static mut uriSafeToPointToA: *const ::core::ffi::c_char = b"X\0" as *const u8
    as *const ::core::ffi::c_char;
#[no_mangle]
pub static mut uriConstPwdA: *const ::core::ffi::c_char = b".\0" as *const u8
    as *const ::core::ffi::c_char;
#[no_mangle]
pub static mut uriConstParentA: *const ::core::ffi::c_char = b"..\0" as *const u8
    as *const ::core::ffi::c_char;
#[no_mangle]
pub unsafe extern "C" fn uriResetUriA(mut uri: *mut UriUriA) {
    if php_zend_type_core::ptr_is_absent(uri.is_null()) {
        return;
    }
    memset(
        uri as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<UriUriA>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriFreeUriPathA(
    mut uri: *mut UriUriA,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present((*uri).pathHead.is_null()) {
        let mut segWalk: *mut UriPathSegmentA = (*uri).pathHead;
        while php_zend_type_core::ptr_is_present(segWalk.is_null()) {
            let next: *mut UriPathSegmentA = (*segWalk).next as *mut UriPathSegmentA;
            if (*uri).owner == URI_TRUE
                && (*segWalk).text.first != (*segWalk).text.afterLast
            {
                (*memory)
                    .free
                    .expect(
                        "non-null function pointer",
                    )(
                    memory as *mut UriMemoryManagerStruct,
                    (*segWalk).text.first as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                );
            }
            (*segWalk).text.first = ::core::ptr::null::<::core::ffi::c_char>();
            (*segWalk).text.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
            (*segWalk).next = ::core::ptr::null_mut::<UriPathSegmentStructA>();
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                segWalk as *mut ::core::ffi::c_void,
            );
            segWalk = next;
        }
        (*uri).pathHead = ::core::ptr::null_mut::<UriPathSegmentA>();
        (*uri).pathTail = ::core::ptr::null_mut::<UriPathSegmentA>();
    }
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriRangeEqualsA(
    mut a: *const UriTextRangeA,
    mut b: *const UriTextRangeA,
) -> bool {
    if php_zend_type_core::ptr_is_absent(a.is_null()) || php_zend_type_core::ptr_is_absent(b.is_null()) {
        return a == b;
    }
    if php_zend_type_core::ptr_is_absent((*a).first.is_null()) || php_zend_type_core::ptr_is_absent((*b).first.is_null()) {
        return (*a).first == (*b).first;
    }
    let lenA: size_t = (*a).afterLast.offset_from((*a).first) as ::core::ffi::c_long
        as size_t;
    let lenB: size_t = (*b).afterLast.offset_from((*b).first) as ::core::ffi::c_long
        as size_t;
    if lenA != lenB {
        return false_0 != 0;
    }
    return strncmp((*a).first, (*b).first, lenA) == 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn uriCopyRangeA(
    mut destRange: *mut UriTextRangeA,
    mut sourceRange: *const UriTextRangeA,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let lenInChars: size_t = (*sourceRange).afterLast.offset_from((*sourceRange).first)
        as ::core::ffi::c_long as size_t;
    if lenInChars
        > (SIZE_MAX as usize)
            .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
    {
        return URI_FALSE;
    }
    let lenInBytes: size_t = lenInChars
        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_char>() as size_t);
    let mut dup: *mut ::core::ffi::c_char = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, lenInBytes) as *mut ::core::ffi::c_char;
    if php_zend_type_core::ptr_is_absent(dup.is_null()) {
        return URI_FALSE;
    }
    memcpy(
        dup as *mut ::core::ffi::c_void,
        (*sourceRange).first as *const ::core::ffi::c_void,
        lenInBytes,
    );
    (*destRange).first = dup;
    (*destRange).afterLast = dup.offset(lenInChars as isize);
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriCopyRangeAsNeededA(
    mut destRange: *mut UriTextRangeA,
    mut sourceRange: *const UriTextRangeA,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    if php_zend_type_core::ptr_is_absent((*sourceRange).first.is_null()) {
        (*destRange).first = ::core::ptr::null::<::core::ffi::c_char>();
        (*destRange).afterLast = ::core::ptr::null::<::core::ffi::c_char>();
    } else if (*sourceRange).first == (*sourceRange).afterLast {
        (*destRange).first = uriSafeToPointToA;
        (*destRange).afterLast = uriSafeToPointToA;
    } else {
        return uriCopyRangeA(destRange, sourceRange, memory)
    }
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriRemoveDotSegmentsExA(
    mut uri: *mut UriUriA,
    mut relative: UriBool,
    mut pathOwned: UriBool,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let mut walker: *mut UriPathSegmentA = ::core::ptr::null_mut::<UriPathSegmentA>();
    if php_zend_type_core::ptr_is_absent(uri.is_null()) || php_zend_type_core::ptr_is_absent((*uri).pathHead.is_null()) {
        return URI_TRUE;
    }
    walker = (*uri).pathHead;
    (*walker).reserved = NULL;
    loop {
        let mut removeSegment: UriBool = URI_FALSE;
        let len: size_t = (*walker).text.afterLast.offset_from((*walker).text.first)
            as ::core::ffi::c_long as size_t;
        match len {
            1 => {
                if *(*walker).text.first.offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int == '.' as i32
                {
                    let prev: *mut UriPathSegmentA = (*walker).reserved
                        as *mut UriPathSegmentA;
                    let nextBackup: *mut UriPathSegmentA = (*walker).next
                        as *mut UriPathSegmentA;
                    removeSegment = URI_TRUE as UriBool;
                    if walker == (*uri).pathHead && php_zend_type_core::ptr_is_present((*walker).next.is_null()) {
                        if (*(*walker).next).text.first
                            == (*(*walker).next).text.afterLast
                            && uriHasHostA(uri) == URI_FALSE
                        {
                            removeSegment = URI_FALSE as UriBool;
                        } else if php_zend_type_core::value_is_nonzero(relative) {
                            let mut ch: *const ::core::ffi::c_char = (*(*walker).next)
                                .text
                                .first;
                            while ch < (*(*walker).next).text.afterLast {
                                if *ch as ::core::ffi::c_int == ':' as i32 {
                                    removeSegment = URI_FALSE as UriBool;
                                    break;
                                } else {
                                    ch = ch.offset(1);
                                }
                            }
                        }
                    }
                    if php_zend_type_core::value_is_nonzero(removeSegment) {
                        if php_zend_type_core::ptr_is_present((*walker).next.is_null()) {
                            (*(*walker).next).reserved = prev
                                as *mut ::core::ffi::c_void;
                            if php_zend_type_core::ptr_is_absent(prev.is_null()) {
                                (*uri).pathHead = (*walker).next as *mut UriPathSegmentA;
                            } else {
                                (*prev).next = (*walker).next;
                            }
                            if php_zend_type_core::value_is_nonzero(pathOwned)
                                && (*walker).text.first != (*walker).text.afterLast
                            {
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
                        } else {
                            if php_zend_type_core::value_is_nonzero(pathOwned)
                                && (*walker).text.first != (*walker).text.afterLast
                            {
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
                            if php_zend_type_core::ptr_is_absent(prev.is_null()) {
                                if uriHasHostA(uri) != 0 {
                                    (*walker).text.first = uriSafeToPointToA;
                                    (*walker).text.afterLast = uriSafeToPointToA;
                                } else {
                                    (*memory)
                                        .free
                                        .expect(
                                            "non-null function pointer",
                                        )(
                                        memory as *mut UriMemoryManagerStruct,
                                        walker as *mut ::core::ffi::c_void,
                                    );
                                    (*uri).pathHead = ::core::ptr::null_mut::<
                                        UriPathSegmentA,
                                    >();
                                    (*uri).pathTail = ::core::ptr::null_mut::<
                                        UriPathSegmentA,
                                    >();
                                }
                            } else {
                                (*walker).text.first = uriSafeToPointToA;
                                (*walker).text.afterLast = uriSafeToPointToA;
                            }
                        }
                        walker = nextBackup;
                    }
                }
            }
            2 => {
                if *(*walker).text.first.offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int == '.' as i32
                    && *(*walker).text.first.offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int == '.' as i32
                {
                    let prev_0: *mut UriPathSegmentA = (*walker).reserved
                        as *mut UriPathSegmentA;
                    let mut prevPrev: *mut UriPathSegmentA = ::core::ptr::null_mut::<
                        UriPathSegmentA,
                    >();
                    let nextBackup_0: *mut UriPathSegmentA = (*walker).next
                        as *mut UriPathSegmentA;
                    removeSegment = URI_TRUE as UriBool;
                    if php_zend_type_core::value_is_nonzero(relative) {
                        if php_zend_type_core::ptr_is_absent(prev_0.is_null()) {
                            removeSegment = URI_FALSE as UriBool;
                        } else if php_zend_type_core::ptr_is_present(prev_0.is_null())
                            && (*prev_0).text.afterLast.offset_from((*prev_0).text.first)
                                as ::core::ffi::c_long == 2 as ::core::ffi::c_long
                            && *(*prev_0)
                                .text
                                .first
                                .offset(0 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int == '.' as i32
                            && *(*prev_0)
                                .text
                                .first
                                .offset(1 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int == '.' as i32
                        {
                            removeSegment = URI_FALSE as UriBool;
                        }
                    }
                    if php_zend_type_core::value_is_nonzero(removeSegment) {
                        if php_zend_type_core::ptr_is_present(prev_0.is_null()) {
                            prevPrev = (*prev_0).reserved as *mut UriPathSegmentA;
                            if php_zend_type_core::ptr_is_present(prevPrev.is_null()) {
                                (*prevPrev).next = (*walker).next;
                                if php_zend_type_core::ptr_is_present((*walker).next.is_null()) {
                                    (*(*walker).next).reserved = prevPrev
                                        as *mut ::core::ffi::c_void;
                                } else {
                                    let segment: *mut UriPathSegmentA = (*memory)
                                        .calloc
                                        .expect(
                                            "non-null function pointer",
                                        )(
                                        memory as *mut UriMemoryManagerStruct,
                                        1 as size_t,
                                        ::core::mem::size_of::<UriPathSegmentA>() as size_t,
                                    ) as *mut UriPathSegmentA;
                                    if php_zend_type_core::ptr_is_absent(segment.is_null()) {
                                        if php_zend_type_core::value_is_nonzero(pathOwned)
                                            && (*walker).text.first != (*walker).text.afterLast
                                        {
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
                                        if php_zend_type_core::value_is_nonzero(pathOwned)
                                            && (*prev_0).text.first != (*prev_0).text.afterLast
                                        {
                                            (*memory)
                                                .free
                                                .expect(
                                                    "non-null function pointer",
                                                )(
                                                memory as *mut UriMemoryManagerStruct,
                                                (*prev_0).text.first as *mut ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        (*memory)
                                            .free
                                            .expect(
                                                "non-null function pointer",
                                            )(
                                            memory as *mut UriMemoryManagerStruct,
                                            prev_0 as *mut ::core::ffi::c_void,
                                        );
                                        return URI_FALSE;
                                    }
                                    (*segment).text.first = uriSafeToPointToA;
                                    (*segment).text.afterLast = uriSafeToPointToA;
                                    (*prevPrev).next = segment as *mut UriPathSegmentStructA;
                                    (*uri).pathTail = segment;
                                }
                                if php_zend_type_core::value_is_nonzero(pathOwned)
                                    && (*walker).text.first != (*walker).text.afterLast
                                {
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
                                if php_zend_type_core::value_is_nonzero(pathOwned)
                                    && (*prev_0).text.first != (*prev_0).text.afterLast
                                {
                                    (*memory)
                                        .free
                                        .expect(
                                            "non-null function pointer",
                                        )(
                                        memory as *mut UriMemoryManagerStruct,
                                        (*prev_0).text.first as *mut ::core::ffi::c_char
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                (*memory)
                                    .free
                                    .expect(
                                        "non-null function pointer",
                                    )(
                                    memory as *mut UriMemoryManagerStruct,
                                    prev_0 as *mut ::core::ffi::c_void,
                                );
                                walker = nextBackup_0;
                            } else {
                                if php_zend_type_core::ptr_is_present((*walker).next.is_null()) {
                                    (*uri).pathHead = (*walker).next as *mut UriPathSegmentA;
                                    (*(*walker).next).reserved = NULL;
                                    if php_zend_type_core::value_is_nonzero(pathOwned)
                                        && (*walker).text.first != (*walker).text.afterLast
                                    {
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
                                } else {
                                    let segment_0: *mut UriPathSegmentA = walker;
                                    if php_zend_type_core::value_is_nonzero(pathOwned)
                                        && (*segment_0).text.first != (*segment_0).text.afterLast
                                    {
                                        (*memory)
                                            .free
                                            .expect(
                                                "non-null function pointer",
                                            )(
                                            memory as *mut UriMemoryManagerStruct,
                                            (*segment_0).text.first as *mut ::core::ffi::c_char
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    (*segment_0).text.first = uriSafeToPointToA;
                                    (*segment_0).text.afterLast = uriSafeToPointToA;
                                    (*uri).pathHead = segment_0;
                                    (*uri).pathTail = segment_0;
                                }
                                if php_zend_type_core::value_is_nonzero(pathOwned)
                                    && (*prev_0).text.first != (*prev_0).text.afterLast
                                {
                                    (*memory)
                                        .free
                                        .expect(
                                            "non-null function pointer",
                                        )(
                                        memory as *mut UriMemoryManagerStruct,
                                        (*prev_0).text.first as *mut ::core::ffi::c_char
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                (*memory)
                                    .free
                                    .expect(
                                        "non-null function pointer",
                                    )(
                                    memory as *mut UriMemoryManagerStruct,
                                    prev_0 as *mut ::core::ffi::c_void,
                                );
                                walker = nextBackup_0;
                            }
                        } else {
                            let anotherNextBackup: *mut UriPathSegmentA = (*walker).next
                                as *mut UriPathSegmentA;
                            let mut freeWalker: ::core::ffi::c_int = URI_TRUE;
                            if php_zend_type_core::ptr_is_present((*walker).next.is_null()) {
                                (*uri).pathHead = (*walker).next as *mut UriPathSegmentA;
                                (*(*walker).next).reserved = NULL;
                            } else if php_zend_type_core::value_is_nonzero((*uri).absolutePath) {
                                (*uri).pathHead = ::core::ptr::null_mut::<
                                    UriPathSegmentA,
                                >();
                                (*uri).pathTail = ::core::ptr::null_mut::<
                                    UriPathSegmentA,
                                >();
                            } else {
                                if php_zend_type_core::value_is_nonzero(pathOwned)
                                    && (*walker).text.first != (*walker).text.afterLast
                                {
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
                                (*walker).text.first = uriSafeToPointToA;
                                (*walker).text.afterLast = uriSafeToPointToA;
                                freeWalker = URI_FALSE;
                            }
                            if php_zend_type_core::value_is_nonzero(freeWalker) {
                                if php_zend_type_core::value_is_nonzero(pathOwned)
                                    && (*walker).text.first != (*walker).text.afterLast
                                {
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
                            }
                            walker = anotherNextBackup;
                        }
                    }
                }
            }
            _ => {}
        }
        if php_zend_type_core::value_is_zero(removeSegment) {
            if php_zend_type_core::ptr_is_present((*walker).next.is_null()) {
                (*(*walker).next).reserved = walker as *mut ::core::ffi::c_void;
            } else {
                (*uri).pathTail = walker;
            }
            walker = (*walker).next as *mut UriPathSegmentA;
        }
        if php_zend_type_core::ptr_is_absent(walker.is_null()) {
            break;
        }
    }
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriRemoveDotSegmentsAbsoluteA(
    mut uri: *mut UriUriA,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let ABSOLUTE: UriBool = URI_FALSE;
    if php_zend_type_core::ptr_is_absent(uri.is_null()) {
        return URI_TRUE;
    }
    return uriRemoveDotSegmentsExA(uri, ABSOLUTE, (*uri).owner, memory);
}
#[no_mangle]
pub unsafe extern "C" fn uriHexdigToIntA(
    mut hexdig: ::core::ffi::c_char,
) -> ::core::ffi::c_uchar {
    match hexdig as ::core::ffi::c_int {
        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
            return (9 as ::core::ffi::c_int + hexdig as ::core::ffi::c_int - '9' as i32)
                as ::core::ffi::c_uchar;
        }
        97 | 98 | 99 | 100 | 101 | 102 => {
            return (15 as ::core::ffi::c_int + hexdig as ::core::ffi::c_int - 'f' as i32)
                as ::core::ffi::c_uchar;
        }
        65 | 66 | 67 | 68 | 69 | 70 => {
            return (15 as ::core::ffi::c_int + hexdig as ::core::ffi::c_int - 'F' as i32)
                as ::core::ffi::c_uchar;
        }
        _ => return 0 as ::core::ffi::c_uchar,
    };
}
#[no_mangle]
pub unsafe extern "C" fn uriHexToLetterExA(
    mut value: ::core::ffi::c_uint,
    mut uppercase: UriBool,
) -> ::core::ffi::c_char {
    match value {
        0 => return '0' as i32 as ::core::ffi::c_char,
        1 => return '1' as i32 as ::core::ffi::c_char,
        2 => return '2' as i32 as ::core::ffi::c_char,
        3 => return '3' as i32 as ::core::ffi::c_char,
        4 => return '4' as i32 as ::core::ffi::c_char,
        5 => return '5' as i32 as ::core::ffi::c_char,
        6 => return '6' as i32 as ::core::ffi::c_char,
        7 => return '7' as i32 as ::core::ffi::c_char,
        8 => return '8' as i32 as ::core::ffi::c_char,
        9 => return '9' as i32 as ::core::ffi::c_char,
        10 => {
            return (if uppercase == URI_TRUE { 'A' as i32 } else { 'a' as i32 })
                as ::core::ffi::c_char;
        }
        11 => {
            return (if uppercase == URI_TRUE { 'B' as i32 } else { 'b' as i32 })
                as ::core::ffi::c_char;
        }
        12 => {
            return (if uppercase == URI_TRUE { 'C' as i32 } else { 'c' as i32 })
                as ::core::ffi::c_char;
        }
        13 => {
            return (if uppercase == URI_TRUE { 'D' as i32 } else { 'd' as i32 })
                as ::core::ffi::c_char;
        }
        14 => {
            return (if uppercase == URI_TRUE { 'E' as i32 } else { 'e' as i32 })
                as ::core::ffi::c_char;
        }
        _ => {
            return (if uppercase == URI_TRUE { 'F' as i32 } else { 'f' as i32 })
                as ::core::ffi::c_char;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn uriHasHostA(mut uri: *const UriUriA) -> UriBool {
    return (php_zend_type_core::ptr_is_present(uri.is_null())
        && (php_zend_type_core::ptr_is_present((*uri).hostText.first.is_null()) || php_zend_type_core::ptr_is_present((*uri).hostData.ip4.is_null())
            || php_zend_type_core::ptr_is_present((*uri).hostData.ip6.is_null()))) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn uriCopyPathA(
    mut dest: *mut UriUriA,
    mut source: *const UriUriA,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    if php_zend_type_core::ptr_is_absent((*source).pathHead.is_null()) {
        (*dest).pathHead = ::core::ptr::null_mut::<UriPathSegmentA>();
        (*dest).pathTail = ::core::ptr::null_mut::<UriPathSegmentA>();
    } else {
        let mut sourceWalker: *mut UriPathSegmentA = (*source).pathHead;
        let mut destPrev: *mut UriPathSegmentA = ::core::ptr::null_mut::<
            UriPathSegmentA,
        >();
        loop {
            let mut cur: *mut UriPathSegmentA = (*memory)
                .malloc
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                ::core::mem::size_of::<UriPathSegmentA>() as size_t,
            ) as *mut UriPathSegmentA;
            if php_zend_type_core::ptr_is_absent(cur.is_null()) {
                if php_zend_type_core::ptr_is_present(destPrev.is_null()) {
                    (*destPrev).next = ::core::ptr::null_mut::<UriPathSegmentStructA>();
                }
                return URI_FALSE;
            }
            (*cur).text = (*sourceWalker).text;
            if php_zend_type_core::ptr_is_absent(destPrev.is_null()) {
                (*dest).pathHead = cur;
            } else {
                (*destPrev).next = cur as *mut UriPathSegmentStructA;
            }
            destPrev = cur;
            sourceWalker = (*sourceWalker).next as *mut UriPathSegmentA;
            if php_zend_type_core::ptr_is_absent(sourceWalker.is_null()) {
                break;
            }
        }
        (*dest).pathTail = destPrev;
        (*(*dest).pathTail).next = ::core::ptr::null_mut::<UriPathSegmentStructA>();
    }
    (*dest).absolutePath = (*source).absolutePath;
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriCopyAuthorityA(
    mut dest: *mut UriUriA,
    mut source: *const UriUriA,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    (*dest).userInfo = (*source).userInfo;
    (*dest).hostText = (*source).hostText;
    if php_zend_type_core::ptr_is_present((*source).hostData.ip4.is_null()) {
        (*dest).hostData.ip4 = (*memory)
            .malloc
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            ::core::mem::size_of::<UriIp4>() as size_t,
        ) as *mut UriIp4;
        if php_zend_type_core::ptr_is_absent((*dest).hostData.ip4.is_null()) {
            return URI_FALSE;
        }
        *(*dest).hostData.ip4 = *(*source).hostData.ip4;
        (*dest).hostData.ip6 = ::core::ptr::null_mut::<UriIp6>();
        (*dest).hostData.ipFuture.first = ::core::ptr::null::<::core::ffi::c_char>();
        (*dest).hostData.ipFuture.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
    } else if php_zend_type_core::ptr_is_present((*source).hostData.ip6.is_null()) {
        (*dest).hostData.ip4 = ::core::ptr::null_mut::<UriIp4>();
        (*dest).hostData.ip6 = (*memory)
            .malloc
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            ::core::mem::size_of::<UriIp6>() as size_t,
        ) as *mut UriIp6;
        if php_zend_type_core::ptr_is_absent((*dest).hostData.ip6.is_null()) {
            return URI_FALSE;
        }
        *(*dest).hostData.ip6 = *(*source).hostData.ip6;
        (*dest).hostData.ipFuture.first = ::core::ptr::null::<::core::ffi::c_char>();
        (*dest).hostData.ipFuture.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
    } else {
        (*dest).hostData.ip4 = ::core::ptr::null_mut::<UriIp4>();
        (*dest).hostData.ip6 = ::core::ptr::null_mut::<UriIp6>();
        (*dest).hostData.ipFuture = (*source).hostData.ipFuture;
    }
    (*dest).portText = (*source).portText;
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriFixAmbiguityA(
    mut uri: *mut UriUriA,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let mut segment: *mut UriPathSegmentA = ::core::ptr::null_mut::<UriPathSegmentA>();
    if php_zend_type_core::value_is_nonzero((*uri).absolutePath) && php_zend_type_core::ptr_is_present((*uri).pathHead.is_null())
        && (*(*uri).pathHead).text.afterLast == (*(*uri).pathHead).text.first
        || php_zend_type_core::value_is_zero((*uri).absolutePath) && php_zend_type_core::ptr_is_present((*uri).pathHead.is_null())
            && !(*(*uri).pathHead).next.is_null()
            && (*(*uri).pathHead).text.afterLast == (*(*uri).pathHead).text.first
            && (*(*(*uri).pathHead).next).text.afterLast
                == (*(*(*uri).pathHead).next).text.first
    {} else {
        return URI_TRUE
    }
    segment = (*memory)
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
    (*segment).next = (*uri).pathHead as *mut UriPathSegmentStructA;
    (*segment).text.first = uriConstPwdA;
    (*segment).text.afterLast = uriConstPwdA.offset(1 as ::core::ffi::c_int as isize);
    (*uri).pathHead = segment;
    return URI_TRUE;
}
unsafe extern "C" fn uriPrependNewDotSegmentA(
    mut uri: *mut UriUriA,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let segment: *mut UriPathSegmentA = (*memory)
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
    (*segment).next = (*uri).pathHead as *mut UriPathSegmentStructA;
    let mut dotRange: UriTextRangeA = UriTextRangeStructA {
        first: ::core::ptr::null::<::core::ffi::c_char>(),
        afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    dotRange.first = uriConstPwdA;
    dotRange.afterLast = uriConstPwdA.offset(1 as ::core::ffi::c_int as isize);
    if (*uri).owner == URI_TRUE {
        if uriCopyRangeA(&raw mut (*segment).text, &raw mut dotRange, memory)
            == URI_FALSE
        {
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                segment as *mut ::core::ffi::c_void,
            );
            return URI_FALSE;
        }
    } else {
        (*segment).text = dotRange;
    }
    (*uri).pathHead = segment;
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriFixPathNoSchemeA(
    mut uri: *mut UriUriA,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    if (*uri).absolutePath == URI_TRUE || php_zend_type_core::ptr_is_absent((*uri).pathHead.is_null())
        || php_zend_type_core::ptr_is_present((*uri).scheme.first.is_null()) || uriHasHostA(uri) != 0
    {
        return URI_TRUE;
    }
    let mut colonFound: UriBool = URI_FALSE;
    let mut walker: *const ::core::ffi::c_char = (*(*uri).pathHead).text.first;
    while walker < (*(*uri).pathHead).text.afterLast {
        if *walker.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == ':' as i32
        {
            colonFound = URI_TRUE as UriBool;
            break;
        } else {
            walker = walker.offset(1);
        }
    }
    if colonFound == URI_FALSE {
        return URI_TRUE;
    }
    return uriPrependNewDotSegmentA(uri, memory);
}
#[no_mangle]
pub unsafe extern "C" fn uriEnsureThatPathIsNotMistakenForHostA(
    mut uri: *mut UriUriA,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    if uriHasHostA(uri) == URI_TRUE || (*uri).absolutePath == URI_FALSE
        || php_zend_type_core::ptr_is_absent((*uri).pathHead.is_null()) || (*uri).pathHead == (*uri).pathTail
        || (*(*uri).pathHead).text.first != (*(*uri).pathHead).text.afterLast
    {
        return URI_TRUE;
    }
    return uriPrependNewDotSegmentA(uri, memory);
}
#[no_mangle]
pub unsafe extern "C" fn uriFixEmptyTrailSegmentA(
    mut uri: *mut UriUriA,
    mut memory: *mut UriMemoryManager,
) {
    if php_zend_type_core::value_is_zero((*uri).absolutePath) && uriHasHostA(uri) == 0 && php_zend_type_core::ptr_is_present((*uri).pathHead.is_null())
        && (*(*uri).pathHead).next.is_null()
        && (*(*uri).pathHead).text.first == (*(*uri).pathHead).text.afterLast
    {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*uri).pathHead as *mut ::core::ffi::c_void,
        );
        (*uri).pathHead = ::core::ptr::null_mut::<UriPathSegmentA>();
        (*uri).pathTail = ::core::ptr::null_mut::<UriPathSegmentA>();
    }
}
#[no_mangle]
pub static mut uriSafeToPointToW: *const wchar_t = unsafe {
    (b"X\0\0\0\0\0\0\0" as *const u8 as *const [u8; 8]) as *const wchar_t
};
#[no_mangle]
pub static mut uriConstPwdW: *const wchar_t = unsafe {
    (b".\0\0\0\0\0\0\0" as *const u8 as *const [u8; 8]) as *const wchar_t
};
#[no_mangle]
pub static mut uriConstParentW: *const wchar_t = unsafe {
    (b".\0\0\0.\0\0\0\0\0\0\0" as *const u8 as *const [u8; 12]) as *const wchar_t
};
#[no_mangle]
pub unsafe extern "C" fn uriResetUriW(mut uri: *mut UriUriW) {
    if php_zend_type_core::ptr_is_absent(uri.is_null()) {
        return;
    }
    memset(
        uri as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<UriUriW>() as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriFreeUriPathW(
    mut uri: *mut UriUriW,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    if php_zend_type_core::ptr_is_present((*uri).pathHead.is_null()) {
        let mut segWalk: *mut UriPathSegmentW = (*uri).pathHead;
        while php_zend_type_core::ptr_is_present(segWalk.is_null()) {
            let next: *mut UriPathSegmentW = (*segWalk).next as *mut UriPathSegmentW;
            if (*uri).owner == URI_TRUE
                && (*segWalk).text.first != (*segWalk).text.afterLast
            {
                (*memory)
                    .free
                    .expect(
                        "non-null function pointer",
                    )(
                    memory as *mut UriMemoryManagerStruct,
                    (*segWalk).text.first as *mut wchar_t as *mut ::core::ffi::c_void,
                );
            }
            (*segWalk).text.first = ::core::ptr::null::<wchar_t>();
            (*segWalk).text.afterLast = ::core::ptr::null::<wchar_t>();
            (*segWalk).next = ::core::ptr::null_mut::<UriPathSegmentStructW>();
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                segWalk as *mut ::core::ffi::c_void,
            );
            segWalk = next;
        }
        (*uri).pathHead = ::core::ptr::null_mut::<UriPathSegmentW>();
        (*uri).pathTail = ::core::ptr::null_mut::<UriPathSegmentW>();
    }
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriRangeEqualsW(
    mut a: *const UriTextRangeW,
    mut b: *const UriTextRangeW,
) -> bool {
    if php_zend_type_core::ptr_is_absent(a.is_null()) || php_zend_type_core::ptr_is_absent(b.is_null()) {
        return a == b;
    }
    if php_zend_type_core::ptr_is_absent((*a).first.is_null()) || php_zend_type_core::ptr_is_absent((*b).first.is_null()) {
        return (*a).first == (*b).first;
    }
    let lenA: size_t = (*a).afterLast.offset_from((*a).first) as ::core::ffi::c_long
        as size_t;
    let lenB: size_t = (*b).afterLast.offset_from((*b).first) as ::core::ffi::c_long
        as size_t;
    if lenA != lenB {
        return false_0 != 0;
    }
    return wcsncmp((*a).first, (*b).first, lenA) == 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn uriCopyRangeW(
    mut destRange: *mut UriTextRangeW,
    mut sourceRange: *const UriTextRangeW,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let lenInChars: size_t = (*sourceRange).afterLast.offset_from((*sourceRange).first)
        as ::core::ffi::c_long as size_t;
    if lenInChars
        > (SIZE_MAX as usize).wrapping_div(::core::mem::size_of::<wchar_t>() as usize)
    {
        return URI_FALSE;
    }
    let lenInBytes: size_t = lenInChars
        .wrapping_mul(::core::mem::size_of::<wchar_t>() as size_t);
    let mut dup: *mut wchar_t = (*memory)
        .malloc
        .expect(
            "non-null function pointer",
        )(memory as *mut UriMemoryManagerStruct, lenInBytes) as *mut wchar_t;
    if php_zend_type_core::ptr_is_absent(dup.is_null()) {
        return URI_FALSE;
    }
    memcpy(
        dup as *mut ::core::ffi::c_void,
        (*sourceRange).first as *const ::core::ffi::c_void,
        lenInBytes,
    );
    (*destRange).first = dup;
    (*destRange).afterLast = dup.offset(lenInChars as isize);
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriCopyRangeAsNeededW(
    mut destRange: *mut UriTextRangeW,
    mut sourceRange: *const UriTextRangeW,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    if php_zend_type_core::ptr_is_absent((*sourceRange).first.is_null()) {
        (*destRange).first = ::core::ptr::null::<wchar_t>();
        (*destRange).afterLast = ::core::ptr::null::<wchar_t>();
    } else if (*sourceRange).first == (*sourceRange).afterLast {
        (*destRange).first = uriSafeToPointToW;
        (*destRange).afterLast = uriSafeToPointToW;
    } else {
        return uriCopyRangeW(destRange, sourceRange, memory)
    }
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriRemoveDotSegmentsExW(
    mut uri: *mut UriUriW,
    mut relative: UriBool,
    mut pathOwned: UriBool,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let mut walker: *mut UriPathSegmentW = ::core::ptr::null_mut::<UriPathSegmentW>();
    if php_zend_type_core::ptr_is_absent(uri.is_null()) || php_zend_type_core::ptr_is_absent((*uri).pathHead.is_null()) {
        return URI_TRUE;
    }
    walker = (*uri).pathHead;
    (*walker).reserved = NULL_0;
    loop {
        let mut removeSegment: UriBool = URI_FALSE;
        let len: size_t = (*walker).text.afterLast.offset_from((*walker).text.first)
            as ::core::ffi::c_long as size_t;
        match len {
            1 => {
                if *(*walker).text.first.offset(0 as ::core::ffi::c_int as isize)
                    == '.' as i32
                {
                    let prev: *mut UriPathSegmentW = (*walker).reserved
                        as *mut UriPathSegmentW;
                    let nextBackup: *mut UriPathSegmentW = (*walker).next
                        as *mut UriPathSegmentW;
                    removeSegment = URI_TRUE as UriBool;
                    if walker == (*uri).pathHead && php_zend_type_core::ptr_is_present((*walker).next.is_null()) {
                        if (*(*walker).next).text.first
                            == (*(*walker).next).text.afterLast
                            && uriHasHostW(uri) == URI_FALSE
                        {
                            removeSegment = URI_FALSE as UriBool;
                        } else if php_zend_type_core::value_is_nonzero(relative) {
                            let mut ch: *const wchar_t = (*(*walker).next).text.first;
                            while ch < (*(*walker).next).text.afterLast {
                                if *ch == ':' as i32 {
                                    removeSegment = URI_FALSE as UriBool;
                                    break;
                                } else {
                                    ch = ch.offset(1);
                                }
                            }
                        }
                    }
                    if php_zend_type_core::value_is_nonzero(removeSegment) {
                        if php_zend_type_core::ptr_is_present((*walker).next.is_null()) {
                            (*(*walker).next).reserved = prev
                                as *mut ::core::ffi::c_void;
                            if php_zend_type_core::ptr_is_absent(prev.is_null()) {
                                (*uri).pathHead = (*walker).next as *mut UriPathSegmentW;
                            } else {
                                (*prev).next = (*walker).next;
                            }
                            if php_zend_type_core::value_is_nonzero(pathOwned)
                                && (*walker).text.first != (*walker).text.afterLast
                            {
                                (*memory)
                                    .free
                                    .expect(
                                        "non-null function pointer",
                                    )(
                                    memory as *mut UriMemoryManagerStruct,
                                    (*walker).text.first as *mut wchar_t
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
                        } else {
                            if php_zend_type_core::value_is_nonzero(pathOwned)
                                && (*walker).text.first != (*walker).text.afterLast
                            {
                                (*memory)
                                    .free
                                    .expect(
                                        "non-null function pointer",
                                    )(
                                    memory as *mut UriMemoryManagerStruct,
                                    (*walker).text.first as *mut wchar_t
                                        as *mut ::core::ffi::c_void,
                                );
                            }
                            if php_zend_type_core::ptr_is_absent(prev.is_null()) {
                                if uriHasHostW(uri) != 0 {
                                    (*walker).text.first = uriSafeToPointToW;
                                    (*walker).text.afterLast = uriSafeToPointToW;
                                } else {
                                    (*memory)
                                        .free
                                        .expect(
                                            "non-null function pointer",
                                        )(
                                        memory as *mut UriMemoryManagerStruct,
                                        walker as *mut ::core::ffi::c_void,
                                    );
                                    (*uri).pathHead = ::core::ptr::null_mut::<
                                        UriPathSegmentW,
                                    >();
                                    (*uri).pathTail = ::core::ptr::null_mut::<
                                        UriPathSegmentW,
                                    >();
                                }
                            } else {
                                (*walker).text.first = uriSafeToPointToW;
                                (*walker).text.afterLast = uriSafeToPointToW;
                            }
                        }
                        walker = nextBackup;
                    }
                }
            }
            2 => {
                if *(*walker).text.first.offset(0 as ::core::ffi::c_int as isize)
                    == '.' as i32
                    && *(*walker).text.first.offset(1 as ::core::ffi::c_int as isize)
                        == '.' as i32
                {
                    let prev_0: *mut UriPathSegmentW = (*walker).reserved
                        as *mut UriPathSegmentW;
                    let mut prevPrev: *mut UriPathSegmentW = ::core::ptr::null_mut::<
                        UriPathSegmentW,
                    >();
                    let nextBackup_0: *mut UriPathSegmentW = (*walker).next
                        as *mut UriPathSegmentW;
                    removeSegment = URI_TRUE as UriBool;
                    if php_zend_type_core::value_is_nonzero(relative) {
                        if php_zend_type_core::ptr_is_absent(prev_0.is_null()) {
                            removeSegment = URI_FALSE as UriBool;
                        } else if php_zend_type_core::ptr_is_present(prev_0.is_null())
                            && (*prev_0).text.afterLast.offset_from((*prev_0).text.first)
                                as ::core::ffi::c_long == 2 as ::core::ffi::c_long
                            && *(*prev_0)
                                .text
                                .first
                                .offset(0 as ::core::ffi::c_int as isize) == '.' as i32
                            && *(*prev_0)
                                .text
                                .first
                                .offset(1 as ::core::ffi::c_int as isize) == '.' as i32
                        {
                            removeSegment = URI_FALSE as UriBool;
                        }
                    }
                    if php_zend_type_core::value_is_nonzero(removeSegment) {
                        if php_zend_type_core::ptr_is_present(prev_0.is_null()) {
                            prevPrev = (*prev_0).reserved as *mut UriPathSegmentW;
                            if php_zend_type_core::ptr_is_present(prevPrev.is_null()) {
                                (*prevPrev).next = (*walker).next;
                                if php_zend_type_core::ptr_is_present((*walker).next.is_null()) {
                                    (*(*walker).next).reserved = prevPrev
                                        as *mut ::core::ffi::c_void;
                                } else {
                                    let segment: *mut UriPathSegmentW = (*memory)
                                        .calloc
                                        .expect(
                                            "non-null function pointer",
                                        )(
                                        memory as *mut UriMemoryManagerStruct,
                                        1 as size_t,
                                        ::core::mem::size_of::<UriPathSegmentW>() as size_t,
                                    ) as *mut UriPathSegmentW;
                                    if php_zend_type_core::ptr_is_absent(segment.is_null()) {
                                        if php_zend_type_core::value_is_nonzero(pathOwned)
                                            && (*walker).text.first != (*walker).text.afterLast
                                        {
                                            (*memory)
                                                .free
                                                .expect(
                                                    "non-null function pointer",
                                                )(
                                                memory as *mut UriMemoryManagerStruct,
                                                (*walker).text.first as *mut wchar_t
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
                                        if php_zend_type_core::value_is_nonzero(pathOwned)
                                            && (*prev_0).text.first != (*prev_0).text.afterLast
                                        {
                                            (*memory)
                                                .free
                                                .expect(
                                                    "non-null function pointer",
                                                )(
                                                memory as *mut UriMemoryManagerStruct,
                                                (*prev_0).text.first as *mut wchar_t
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        (*memory)
                                            .free
                                            .expect(
                                                "non-null function pointer",
                                            )(
                                            memory as *mut UriMemoryManagerStruct,
                                            prev_0 as *mut ::core::ffi::c_void,
                                        );
                                        return URI_FALSE;
                                    }
                                    (*segment).text.first = uriSafeToPointToW;
                                    (*segment).text.afterLast = uriSafeToPointToW;
                                    (*prevPrev).next = segment as *mut UriPathSegmentStructW;
                                    (*uri).pathTail = segment;
                                }
                                if php_zend_type_core::value_is_nonzero(pathOwned)
                                    && (*walker).text.first != (*walker).text.afterLast
                                {
                                    (*memory)
                                        .free
                                        .expect(
                                            "non-null function pointer",
                                        )(
                                        memory as *mut UriMemoryManagerStruct,
                                        (*walker).text.first as *mut wchar_t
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
                                if php_zend_type_core::value_is_nonzero(pathOwned)
                                    && (*prev_0).text.first != (*prev_0).text.afterLast
                                {
                                    (*memory)
                                        .free
                                        .expect(
                                            "non-null function pointer",
                                        )(
                                        memory as *mut UriMemoryManagerStruct,
                                        (*prev_0).text.first as *mut wchar_t
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                (*memory)
                                    .free
                                    .expect(
                                        "non-null function pointer",
                                    )(
                                    memory as *mut UriMemoryManagerStruct,
                                    prev_0 as *mut ::core::ffi::c_void,
                                );
                                walker = nextBackup_0;
                            } else {
                                if php_zend_type_core::ptr_is_present((*walker).next.is_null()) {
                                    (*uri).pathHead = (*walker).next as *mut UriPathSegmentW;
                                    (*(*walker).next).reserved = NULL_0;
                                    if php_zend_type_core::value_is_nonzero(pathOwned)
                                        && (*walker).text.first != (*walker).text.afterLast
                                    {
                                        (*memory)
                                            .free
                                            .expect(
                                                "non-null function pointer",
                                            )(
                                            memory as *mut UriMemoryManagerStruct,
                                            (*walker).text.first as *mut wchar_t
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
                                } else {
                                    let segment_0: *mut UriPathSegmentW = walker;
                                    if php_zend_type_core::value_is_nonzero(pathOwned)
                                        && (*segment_0).text.first != (*segment_0).text.afterLast
                                    {
                                        (*memory)
                                            .free
                                            .expect(
                                                "non-null function pointer",
                                            )(
                                            memory as *mut UriMemoryManagerStruct,
                                            (*segment_0).text.first as *mut wchar_t
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    (*segment_0).text.first = uriSafeToPointToW;
                                    (*segment_0).text.afterLast = uriSafeToPointToW;
                                    (*uri).pathHead = segment_0;
                                    (*uri).pathTail = segment_0;
                                }
                                if php_zend_type_core::value_is_nonzero(pathOwned)
                                    && (*prev_0).text.first != (*prev_0).text.afterLast
                                {
                                    (*memory)
                                        .free
                                        .expect(
                                            "non-null function pointer",
                                        )(
                                        memory as *mut UriMemoryManagerStruct,
                                        (*prev_0).text.first as *mut wchar_t
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                (*memory)
                                    .free
                                    .expect(
                                        "non-null function pointer",
                                    )(
                                    memory as *mut UriMemoryManagerStruct,
                                    prev_0 as *mut ::core::ffi::c_void,
                                );
                                walker = nextBackup_0;
                            }
                        } else {
                            let anotherNextBackup: *mut UriPathSegmentW = (*walker).next
                                as *mut UriPathSegmentW;
                            let mut freeWalker: ::core::ffi::c_int = URI_TRUE;
                            if php_zend_type_core::ptr_is_present((*walker).next.is_null()) {
                                (*uri).pathHead = (*walker).next as *mut UriPathSegmentW;
                                (*(*walker).next).reserved = NULL_0;
                            } else if php_zend_type_core::value_is_nonzero((*uri).absolutePath) {
                                (*uri).pathHead = ::core::ptr::null_mut::<
                                    UriPathSegmentW,
                                >();
                                (*uri).pathTail = ::core::ptr::null_mut::<
                                    UriPathSegmentW,
                                >();
                            } else {
                                if php_zend_type_core::value_is_nonzero(pathOwned)
                                    && (*walker).text.first != (*walker).text.afterLast
                                {
                                    (*memory)
                                        .free
                                        .expect(
                                            "non-null function pointer",
                                        )(
                                        memory as *mut UriMemoryManagerStruct,
                                        (*walker).text.first as *mut wchar_t
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                (*walker).text.first = uriSafeToPointToW;
                                (*walker).text.afterLast = uriSafeToPointToW;
                                freeWalker = URI_FALSE;
                            }
                            if php_zend_type_core::value_is_nonzero(freeWalker) {
                                if php_zend_type_core::value_is_nonzero(pathOwned)
                                    && (*walker).text.first != (*walker).text.afterLast
                                {
                                    (*memory)
                                        .free
                                        .expect(
                                            "non-null function pointer",
                                        )(
                                        memory as *mut UriMemoryManagerStruct,
                                        (*walker).text.first as *mut wchar_t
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
                            }
                            walker = anotherNextBackup;
                        }
                    }
                }
            }
            _ => {}
        }
        if php_zend_type_core::value_is_zero(removeSegment) {
            if php_zend_type_core::ptr_is_present((*walker).next.is_null()) {
                (*(*walker).next).reserved = walker as *mut ::core::ffi::c_void;
            } else {
                (*uri).pathTail = walker;
            }
            walker = (*walker).next as *mut UriPathSegmentW;
        }
        if php_zend_type_core::ptr_is_absent(walker.is_null()) {
            break;
        }
    }
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriRemoveDotSegmentsAbsoluteW(
    mut uri: *mut UriUriW,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let ABSOLUTE: UriBool = URI_FALSE;
    if php_zend_type_core::ptr_is_absent(uri.is_null()) {
        return URI_TRUE;
    }
    return uriRemoveDotSegmentsExW(uri, ABSOLUTE, (*uri).owner, memory);
}
#[no_mangle]
pub unsafe extern "C" fn uriHexdigToIntW(mut hexdig: wchar_t) -> ::core::ffi::c_uchar {
    match hexdig {
        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
            return (9 as wchar_t).wrapping_add(hexdig).wrapping_sub('9' as i32)
                as ::core::ffi::c_uchar;
        }
        97 | 98 | 99 | 100 | 101 | 102 => {
            return (15 as wchar_t).wrapping_add(hexdig).wrapping_sub('f' as i32)
                as ::core::ffi::c_uchar;
        }
        65 | 66 | 67 | 68 | 69 | 70 => {
            return (15 as wchar_t).wrapping_add(hexdig).wrapping_sub('F' as i32)
                as ::core::ffi::c_uchar;
        }
        _ => return 0 as ::core::ffi::c_uchar,
    };
}
#[no_mangle]
pub unsafe extern "C" fn uriHexToLetterExW(
    mut value: ::core::ffi::c_uint,
    mut uppercase: UriBool,
) -> wchar_t {
    match value {
        0 => return '0' as i32,
        1 => return '1' as i32,
        2 => return '2' as i32,
        3 => return '3' as i32,
        4 => return '4' as i32,
        5 => return '5' as i32,
        6 => return '6' as i32,
        7 => return '7' as i32,
        8 => return '8' as i32,
        9 => return '9' as i32,
        10 => return if uppercase == URI_TRUE { 'A' as i32 } else { 'a' as i32 },
        11 => return if uppercase == URI_TRUE { 'B' as i32 } else { 'b' as i32 },
        12 => return if uppercase == URI_TRUE { 'C' as i32 } else { 'c' as i32 },
        13 => return if uppercase == URI_TRUE { 'D' as i32 } else { 'd' as i32 },
        14 => return if uppercase == URI_TRUE { 'E' as i32 } else { 'e' as i32 },
        _ => return if uppercase == URI_TRUE { 'F' as i32 } else { 'f' as i32 },
    };
}
#[no_mangle]
pub unsafe extern "C" fn uriHasHostW(mut uri: *const UriUriW) -> UriBool {
    return (php_zend_type_core::ptr_is_present(uri.is_null())
        && (php_zend_type_core::ptr_is_present((*uri).hostText.first.is_null()) || php_zend_type_core::ptr_is_present((*uri).hostData.ip4.is_null())
            || php_zend_type_core::ptr_is_present((*uri).hostData.ip6.is_null()))) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn uriCopyPathW(
    mut dest: *mut UriUriW,
    mut source: *const UriUriW,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    if php_zend_type_core::ptr_is_absent((*source).pathHead.is_null()) {
        (*dest).pathHead = ::core::ptr::null_mut::<UriPathSegmentW>();
        (*dest).pathTail = ::core::ptr::null_mut::<UriPathSegmentW>();
    } else {
        let mut sourceWalker: *mut UriPathSegmentW = (*source).pathHead;
        let mut destPrev: *mut UriPathSegmentW = ::core::ptr::null_mut::<
            UriPathSegmentW,
        >();
        loop {
            let mut cur: *mut UriPathSegmentW = (*memory)
                .malloc
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                ::core::mem::size_of::<UriPathSegmentW>() as size_t,
            ) as *mut UriPathSegmentW;
            if php_zend_type_core::ptr_is_absent(cur.is_null()) {
                if php_zend_type_core::ptr_is_present(destPrev.is_null()) {
                    (*destPrev).next = ::core::ptr::null_mut::<UriPathSegmentStructW>();
                }
                return URI_FALSE;
            }
            (*cur).text = (*sourceWalker).text;
            if php_zend_type_core::ptr_is_absent(destPrev.is_null()) {
                (*dest).pathHead = cur;
            } else {
                (*destPrev).next = cur as *mut UriPathSegmentStructW;
            }
            destPrev = cur;
            sourceWalker = (*sourceWalker).next as *mut UriPathSegmentW;
            if php_zend_type_core::ptr_is_absent(sourceWalker.is_null()) {
                break;
            }
        }
        (*dest).pathTail = destPrev;
        (*(*dest).pathTail).next = ::core::ptr::null_mut::<UriPathSegmentStructW>();
    }
    (*dest).absolutePath = (*source).absolutePath;
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriCopyAuthorityW(
    mut dest: *mut UriUriW,
    mut source: *const UriUriW,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    (*dest).userInfo = (*source).userInfo;
    (*dest).hostText = (*source).hostText;
    if php_zend_type_core::ptr_is_present((*source).hostData.ip4.is_null()) {
        (*dest).hostData.ip4 = (*memory)
            .malloc
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            ::core::mem::size_of::<UriIp4>() as size_t,
        ) as *mut UriIp4;
        if php_zend_type_core::ptr_is_absent((*dest).hostData.ip4.is_null()) {
            return URI_FALSE;
        }
        *(*dest).hostData.ip4 = *(*source).hostData.ip4;
        (*dest).hostData.ip6 = ::core::ptr::null_mut::<UriIp6>();
        (*dest).hostData.ipFuture.first = ::core::ptr::null::<wchar_t>();
        (*dest).hostData.ipFuture.afterLast = ::core::ptr::null::<wchar_t>();
    } else if php_zend_type_core::ptr_is_present((*source).hostData.ip6.is_null()) {
        (*dest).hostData.ip4 = ::core::ptr::null_mut::<UriIp4>();
        (*dest).hostData.ip6 = (*memory)
            .malloc
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            ::core::mem::size_of::<UriIp6>() as size_t,
        ) as *mut UriIp6;
        if php_zend_type_core::ptr_is_absent((*dest).hostData.ip6.is_null()) {
            return URI_FALSE;
        }
        *(*dest).hostData.ip6 = *(*source).hostData.ip6;
        (*dest).hostData.ipFuture.first = ::core::ptr::null::<wchar_t>();
        (*dest).hostData.ipFuture.afterLast = ::core::ptr::null::<wchar_t>();
    } else {
        (*dest).hostData.ip4 = ::core::ptr::null_mut::<UriIp4>();
        (*dest).hostData.ip6 = ::core::ptr::null_mut::<UriIp6>();
        (*dest).hostData.ipFuture = (*source).hostData.ipFuture;
    }
    (*dest).portText = (*source).portText;
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriFixAmbiguityW(
    mut uri: *mut UriUriW,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let mut segment: *mut UriPathSegmentW = ::core::ptr::null_mut::<UriPathSegmentW>();
    if php_zend_type_core::value_is_nonzero((*uri).absolutePath) && php_zend_type_core::ptr_is_present((*uri).pathHead.is_null())
        && (*(*uri).pathHead).text.afterLast == (*(*uri).pathHead).text.first
        || php_zend_type_core::value_is_zero((*uri).absolutePath) && php_zend_type_core::ptr_is_present((*uri).pathHead.is_null())
            && !(*(*uri).pathHead).next.is_null()
            && (*(*uri).pathHead).text.afterLast == (*(*uri).pathHead).text.first
            && (*(*(*uri).pathHead).next).text.afterLast
                == (*(*(*uri).pathHead).next).text.first
    {} else {
        return URI_TRUE
    }
    segment = (*memory)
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
    (*segment).next = (*uri).pathHead as *mut UriPathSegmentStructW;
    (*segment).text.first = uriConstPwdW;
    (*segment).text.afterLast = uriConstPwdW.offset(1 as ::core::ffi::c_int as isize);
    (*uri).pathHead = segment;
    return URI_TRUE;
}
unsafe extern "C" fn uriPrependNewDotSegmentW(
    mut uri: *mut UriUriW,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    let segment: *mut UriPathSegmentW = (*memory)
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
    (*segment).next = (*uri).pathHead as *mut UriPathSegmentStructW;
    let mut dotRange: UriTextRangeW = UriTextRangeStructW {
        first: ::core::ptr::null::<wchar_t>(),
        afterLast: ::core::ptr::null::<wchar_t>(),
    };
    dotRange.first = uriConstPwdW;
    dotRange.afterLast = uriConstPwdW.offset(1 as ::core::ffi::c_int as isize);
    if (*uri).owner == URI_TRUE {
        if uriCopyRangeW(&raw mut (*segment).text, &raw mut dotRange, memory)
            == URI_FALSE
        {
            (*memory)
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                segment as *mut ::core::ffi::c_void,
            );
            return URI_FALSE;
        }
    } else {
        (*segment).text = dotRange;
    }
    (*uri).pathHead = segment;
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriFixPathNoSchemeW(
    mut uri: *mut UriUriW,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    if (*uri).absolutePath == URI_TRUE || php_zend_type_core::ptr_is_absent((*uri).pathHead.is_null())
        || php_zend_type_core::ptr_is_present((*uri).scheme.first.is_null()) || uriHasHostW(uri) != 0
    {
        return URI_TRUE;
    }
    let mut colonFound: UriBool = URI_FALSE;
    let mut walker: *const wchar_t = (*(*uri).pathHead).text.first;
    while walker < (*(*uri).pathHead).text.afterLast {
        if *walker.offset(0 as ::core::ffi::c_int as isize) == ':' as i32 {
            colonFound = URI_TRUE as UriBool;
            break;
        } else {
            walker = walker.offset(1);
        }
    }
    if colonFound == URI_FALSE {
        return URI_TRUE;
    }
    return uriPrependNewDotSegmentW(uri, memory);
}
#[no_mangle]
pub unsafe extern "C" fn uriEnsureThatPathIsNotMistakenForHostW(
    mut uri: *mut UriUriW,
    mut memory: *mut UriMemoryManager,
) -> UriBool {
    if uriHasHostW(uri) == URI_TRUE || (*uri).absolutePath == URI_FALSE
        || php_zend_type_core::ptr_is_absent((*uri).pathHead.is_null()) || (*uri).pathHead == (*uri).pathTail
        || (*(*uri).pathHead).text.first != (*(*uri).pathHead).text.afterLast
    {
        return URI_TRUE;
    }
    return uriPrependNewDotSegmentW(uri, memory);
}
#[no_mangle]
pub unsafe extern "C" fn uriFixEmptyTrailSegmentW(
    mut uri: *mut UriUriW,
    mut memory: *mut UriMemoryManager,
) {
    if php_zend_type_core::value_is_zero((*uri).absolutePath) && uriHasHostW(uri) == 0 && php_zend_type_core::ptr_is_present((*uri).pathHead.is_null())
        && (*(*uri).pathHead).next.is_null()
        && (*(*uri).pathHead).text.first == (*(*uri).pathHead).text.afterLast
    {
        (*memory)
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            (*uri).pathHead as *mut ::core::ffi::c_void,
        );
        (*uri).pathHead = ::core::ptr::null_mut::<UriPathSegmentW>();
        (*uri).pathTail = ::core::ptr::null_mut::<UriPathSegmentW>();
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
