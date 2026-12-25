extern "C" {
    fn uriHasHostA(uri: *const UriUriA) -> UriBool;
    fn uriParseIpSixAddressMmA(
        output: *mut UriIp6,
        first: *const ::core::ffi::c_char,
        afterLast: *const ::core::ffi::c_char,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriMakeOwnerMmA(
        uri: *mut UriUriA,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriIsWellFormedHostIp4A(
        first: *const ::core::ffi::c_char,
        afterLast: *const ::core::ffi::c_char,
    ) -> UriBool;
    fn uriIsWellFormedHostIp6MmA(
        first: *const ::core::ffi::c_char,
        afterLast: *const ::core::ffi::c_char,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriIsWellFormedHostIpFutureMmA(
        first: *const ::core::ffi::c_char,
        afterLast: *const ::core::ffi::c_char,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriIsWellFormedHostRegNameA(
        first: *const ::core::ffi::c_char,
        afterLast: *const ::core::ffi::c_char,
    ) -> UriBool;
    fn uriHasHostW(uri: *const UriUriW) -> UriBool;
    fn uriParseIpSixAddressMmW(
        output: *mut UriIp6,
        first: *const wchar_t,
        afterLast: *const wchar_t,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriMakeOwnerMmW(
        uri: *mut UriUriW,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriIsWellFormedHostIp4W(
        first: *const wchar_t,
        afterLast: *const wchar_t,
    ) -> UriBool;
    fn uriIsWellFormedHostIp6MmW(
        first: *const wchar_t,
        afterLast: *const wchar_t,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriIsWellFormedHostIpFutureMmW(
        first: *const wchar_t,
        afterLast: *const wchar_t,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriIsWellFormedHostRegNameW(
        first: *const wchar_t,
        afterLast: *const wchar_t,
    ) -> UriBool;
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
    fn uriCopyRangeAsNeededA(
        destRange: *mut UriTextRangeA,
        sourceRange: *const UriTextRangeA,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    fn uriEnsureThatPathIsNotMistakenForHostA(
        uri: *mut UriUriA,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    fn uriCopyRangeAsNeededW(
        destRange: *mut UriTextRangeW,
        sourceRange: *const UriTextRangeW,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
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
pub type UriHostTypeEnum = ::core::ffi::c_uint;
pub const URI_HOST_TYPE_REGNAME: UriHostTypeEnum = 3;
pub const URI_HOST_TYPE_IPFUTURE: UriHostTypeEnum = 2;
pub const URI_HOST_TYPE_IP6: UriHostTypeEnum = 1;
pub const URI_HOST_TYPE_IP4: UriHostTypeEnum = 0;
pub type UriHostType = UriHostTypeEnum;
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
pub const URI_ERROR_SETHOST_USERINFO_SET: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const URI_ERROR_SETHOST_PORT_SET: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn uriInternalSetHostMmA(
    mut uri: *mut UriUriA,
    mut hostType: UriHostType,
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
    if php_zend_type_core::ptr_is_absent(first.is_null()) {
        if php_zend_type_core::ptr_is_present((*uri).userInfo.first.is_null()) {
            return URI_ERROR_SETHOST_USERINFO_SET
        } else if php_zend_type_core::ptr_is_present((*uri).portText.first.is_null()) {
            return URI_ERROR_SETHOST_PORT_SET
        }
    }
    if php_zend_type_core::ptr_is_present(first.is_null()) {
        match hostType as ::core::ffi::c_uint {
            0 => {
                if uriIsWellFormedHostIp4A(first, afterLast) == URI_FALSE {
                    return URI_ERROR_SYNTAX;
                }
            }
            1 => {
                let res: ::core::ffi::c_int = uriIsWellFormedHostIp6MmA(
                    first,
                    afterLast,
                    memory,
                ) as ::core::ffi::c_int;
                if res != URI_SUCCESS {
                    return res;
                }
            }
            2 => {
                let res_0: ::core::ffi::c_int = uriIsWellFormedHostIpFutureMmA(
                    first,
                    afterLast,
                    memory,
                ) as ::core::ffi::c_int;
                if res_0 != URI_SUCCESS {
                    return res_0;
                }
            }
            3 => {
                if uriIsWellFormedHostRegNameA(first, afterLast) == URI_FALSE {
                    return URI_ERROR_SYNTAX;
                }
            }
            _ => {}
        }
    }
    let hadHostBefore: UriBool = uriHasHostA(uri) as UriBool;
    if php_zend_type_core::ptr_is_present((*uri).hostData.ipFuture.first.is_null()) {
        (*uri).hostText.first = ::core::ptr::null::<::core::ffi::c_char>();
        (*uri).hostText.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
        if (*uri).owner == URI_TRUE
            && (*uri).hostData.ipFuture.first != (*uri).hostData.ipFuture.afterLast
        {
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
        (*uri).hostData.ipFuture.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
    } else if php_zend_type_core::ptr_is_present((*uri).hostText.first.is_null()) {
        if (*uri).owner == URI_TRUE && (*uri).hostText.first != (*uri).hostText.afterLast
        {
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
    if php_zend_type_core::ptr_is_absent(first.is_null()) {
        if hadHostBefore == URI_TRUE {
            if php_zend_type_core::ptr_is_present((*uri).pathHead.is_null()) {
                (*uri).absolutePath = URI_TRUE as UriBool;
            }
            let success: UriBool = uriEnsureThatPathIsNotMistakenForHostA(uri, memory)
                as UriBool;
            return if success == URI_TRUE { URI_SUCCESS } else { URI_ERROR_MALLOC };
        }
        return URI_SUCCESS;
    }
    if (*uri).owner == URI_FALSE {
        let res_1: ::core::ffi::c_int = uriMakeOwnerMmA(uri, memory)
            as ::core::ffi::c_int;
        if res_1 != URI_SUCCESS {
            return res_1;
        }
    }
    let mut sourceRange: UriTextRangeA = UriTextRangeStructA {
        first: ::core::ptr::null::<::core::ffi::c_char>(),
        afterLast: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    sourceRange.first = first;
    sourceRange.afterLast = afterLast;
    if uriCopyRangeAsNeededA(&raw mut (*uri).hostText, &raw mut sourceRange, memory)
        == URI_FALSE
    {
        return URI_ERROR_MALLOC;
    }
    (*uri).absolutePath = URI_FALSE as UriBool;
    match hostType as ::core::ffi::c_uint {
        0 => {
            (*uri).hostData.ip4 = (*memory)
                .malloc
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                ::core::mem::size_of::<UriIp4>() as size_t,
            ) as *mut UriIp4;
            if php_zend_type_core::ptr_is_absent((*uri).hostData.ip4.is_null()) {
                return URI_ERROR_MALLOC;
            }
            let res_2: ::core::ffi::c_int = uriParseIpFourAddressA(
                &raw mut (*(*uri).hostData.ip4).data as *mut ::core::ffi::c_uchar,
                first,
                afterLast,
            ) as ::core::ffi::c_int;
        }
        1 => {
            (*uri).hostData.ip6 = (*memory)
                .malloc
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                ::core::mem::size_of::<UriIp6>() as size_t,
            ) as *mut UriIp6;
            if php_zend_type_core::ptr_is_absent((*uri).hostData.ip6.is_null()) {
                return URI_ERROR_MALLOC;
            }
            let res_3: ::core::ffi::c_int = uriParseIpSixAddressMmA(
                (*uri).hostData.ip6,
                first,
                afterLast,
                memory,
            ) as ::core::ffi::c_int;
            if res_3 != URI_SUCCESS {
                return res_3;
            }
        }
        2 => {
            (*uri).hostData.ipFuture.first = (*uri).hostText.first;
            (*uri).hostData.ipFuture.afterLast = (*uri).hostText.afterLast;
        }
        3 | _ => {}
    }
    return URI_SUCCESS;
}
#[no_mangle]
pub unsafe extern "C" fn uriInternalSetHostMmW(
    mut uri: *mut UriUriW,
    mut hostType: UriHostType,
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
    if php_zend_type_core::ptr_is_absent(first.is_null()) {
        if php_zend_type_core::ptr_is_present((*uri).userInfo.first.is_null()) {
            return URI_ERROR_SETHOST_USERINFO_SET
        } else if php_zend_type_core::ptr_is_present((*uri).portText.first.is_null()) {
            return URI_ERROR_SETHOST_PORT_SET
        }
    }
    if php_zend_type_core::ptr_is_present(first.is_null()) {
        match hostType as ::core::ffi::c_uint {
            0 => {
                if uriIsWellFormedHostIp4W(first, afterLast) == URI_FALSE {
                    return URI_ERROR_SYNTAX;
                }
            }
            1 => {
                let res: ::core::ffi::c_int = uriIsWellFormedHostIp6MmW(
                    first,
                    afterLast,
                    memory,
                ) as ::core::ffi::c_int;
                if res != URI_SUCCESS {
                    return res;
                }
            }
            2 => {
                let res_0: ::core::ffi::c_int = uriIsWellFormedHostIpFutureMmW(
                    first,
                    afterLast,
                    memory,
                ) as ::core::ffi::c_int;
                if res_0 != URI_SUCCESS {
                    return res_0;
                }
            }
            3 => {
                if uriIsWellFormedHostRegNameW(first, afterLast) == URI_FALSE {
                    return URI_ERROR_SYNTAX;
                }
            }
            _ => {}
        }
    }
    let hadHostBefore: UriBool = uriHasHostW(uri) as UriBool;
    if php_zend_type_core::ptr_is_present((*uri).hostData.ipFuture.first.is_null()) {
        (*uri).hostText.first = ::core::ptr::null::<wchar_t>();
        (*uri).hostText.afterLast = ::core::ptr::null::<wchar_t>();
        if (*uri).owner == URI_TRUE
            && (*uri).hostData.ipFuture.first != (*uri).hostData.ipFuture.afterLast
        {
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
    } else if php_zend_type_core::ptr_is_present((*uri).hostText.first.is_null()) {
        if (*uri).owner == URI_TRUE && (*uri).hostText.first != (*uri).hostText.afterLast
        {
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
    if php_zend_type_core::ptr_is_absent(first.is_null()) {
        if hadHostBefore == URI_TRUE {
            if php_zend_type_core::ptr_is_present((*uri).pathHead.is_null()) {
                (*uri).absolutePath = URI_TRUE as UriBool;
            }
            let success: UriBool = uriEnsureThatPathIsNotMistakenForHostW(uri, memory)
                as UriBool;
            return if success == URI_TRUE { URI_SUCCESS } else { URI_ERROR_MALLOC };
        }
        return URI_SUCCESS;
    }
    if (*uri).owner == URI_FALSE {
        let res_1: ::core::ffi::c_int = uriMakeOwnerMmW(uri, memory)
            as ::core::ffi::c_int;
        if res_1 != URI_SUCCESS {
            return res_1;
        }
    }
    let mut sourceRange: UriTextRangeW = UriTextRangeStructW {
        first: ::core::ptr::null::<wchar_t>(),
        afterLast: ::core::ptr::null::<wchar_t>(),
    };
    sourceRange.first = first;
    sourceRange.afterLast = afterLast;
    if uriCopyRangeAsNeededW(&raw mut (*uri).hostText, &raw mut sourceRange, memory)
        == URI_FALSE
    {
        return URI_ERROR_MALLOC;
    }
    (*uri).absolutePath = URI_FALSE as UriBool;
    match hostType as ::core::ffi::c_uint {
        0 => {
            (*uri).hostData.ip4 = (*memory)
                .malloc
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                ::core::mem::size_of::<UriIp4>() as size_t,
            ) as *mut UriIp4;
            if php_zend_type_core::ptr_is_absent((*uri).hostData.ip4.is_null()) {
                return URI_ERROR_MALLOC;
            }
            let res_2: ::core::ffi::c_int = uriParseIpFourAddressW(
                &raw mut (*(*uri).hostData.ip4).data as *mut ::core::ffi::c_uchar,
                first,
                afterLast,
            ) as ::core::ffi::c_int;
        }
        1 => {
            (*uri).hostData.ip6 = (*memory)
                .malloc
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                ::core::mem::size_of::<UriIp6>() as size_t,
            ) as *mut UriIp6;
            if php_zend_type_core::ptr_is_absent((*uri).hostData.ip6.is_null()) {
                return URI_ERROR_MALLOC;
            }
            let res_3: ::core::ffi::c_int = uriParseIpSixAddressMmW(
                (*uri).hostData.ip6,
                first,
                afterLast,
                memory,
            ) as ::core::ffi::c_int;
            if res_3 != URI_SUCCESS {
                return res_3;
            }
        }
        2 => {
            (*uri).hostData.ipFuture.first = (*uri).hostText.first;
            (*uri).hostData.ipFuture.afterLast = (*uri).hostText.afterLast;
        }
        3 | _ => {}
    }
    return URI_SUCCESS;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
