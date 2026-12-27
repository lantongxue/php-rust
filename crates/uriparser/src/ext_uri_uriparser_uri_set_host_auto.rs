extern "C" {
    fn uriIsWellFormedHostIp4A(
        first: *const ::core::ffi::c_char,
        afterLast: *const ::core::ffi::c_char,
    ) -> UriBool;
    fn uriSetHostRegNameMmA(
        uri: *mut UriUriA,
        first: *const ::core::ffi::c_char,
        afterLast: *const ::core::ffi::c_char,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriIsWellFormedHostIp4W(
        first: *const wchar_t,
        afterLast: *const wchar_t,
    ) -> UriBool;
    fn uriSetHostRegNameMmW(
        uri: *mut UriUriW,
        first: *const wchar_t,
        afterLast: *const wchar_t,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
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
    static mut defaultMemoryManager: UriMemoryManager;
    fn uriMemoryManagerIsComplete(memory: *const UriMemoryManager) -> UriBool;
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
pub type UriTextRangeStructA = php_zend_layout::Uritextrangestructa;
pub type UriTextRangeA = UriTextRangeStructA;
pub type UriPathSegmentStructA = php_zend_layout::Uripathsegmentstructa<UriTextRangeA>;
pub type UriPathSegmentA = UriPathSegmentStructA;
pub type UriHostDataStructA = php_zend_layout::Urihostdatastructa<UriIp4, UriIp6, UriTextRangeA>;
pub type UriHostDataA = UriHostDataStructA;
pub type UriUriStructA = php_zend_layout::Uriuristructa<UriTextRangeA, UriHostDataA, UriPathSegmentA, UriBool>;
pub type UriUriA = UriUriStructA;
pub type UriHostType = UriHostTypeEnum;
pub type UriHostTypeEnum = ::core::ffi::c_uint;
pub const URI_HOST_TYPE_REGNAME: UriHostTypeEnum = 3;
pub const URI_HOST_TYPE_IPFUTURE: UriHostTypeEnum = 2;
pub const URI_HOST_TYPE_IP6: UriHostTypeEnum = 1;
pub const URI_HOST_TYPE_IP4: UriHostTypeEnum = 0;
pub type UriTextRangeStructW = php_zend_layout::Uritextrangestructw<wchar_t>;
pub type UriTextRangeW = UriTextRangeStructW;
pub type UriPathSegmentStructW = php_zend_layout::Uripathsegmentstructw<UriTextRangeW>;
pub type UriPathSegmentW = UriPathSegmentStructW;
pub type UriHostDataStructW = php_zend_layout::Urihostdatastructw<UriIp4, UriIp6, UriTextRangeW>;
pub type UriHostDataW = UriHostDataStructW;
pub type UriUriStructW = php_zend_layout::Uriuristructw<UriTextRangeW, UriHostDataW, UriPathSegmentW, UriBool>;
pub type UriUriW = UriUriStructW;
pub const URI_TRUE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const URI_ERROR_SYNTAX: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const URI_ERROR_NULL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const URI_ERROR_MEMORY_MANAGER_INCOMPLETE: ::core::ffi::c_int = 10
    as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn uriSetHostAutoMmA(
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
    if php_zend_type_core::ptr_is_absent(first.is_null()) || first >= afterLast {
        return uriSetHostRegNameMmA(uri, first, afterLast, memory);
    }
    let mut hostType: UriHostType = URI_HOST_TYPE_IP4;
    if *first.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
        == '[' as i32
    {
        if (afterLast.offset_from(first) as ::core::ffi::c_long)
            < 2 as ::core::ffi::c_long
            || *afterLast.offset(-(1 as ::core::ffi::c_int) as isize)
                as ::core::ffi::c_int != ']' as i32
        {
            return URI_ERROR_SYNTAX;
        }
        first = first.offset(1);
        afterLast = afterLast.offset(-1);
        if first >= afterLast {
            return URI_ERROR_SYNTAX;
        }
        match *first.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int {
            118 | 86 => {
                hostType = URI_HOST_TYPE_IPFUTURE;
            }
            _ => {
                hostType = URI_HOST_TYPE_IP6;
            }
        }
    } else if uriIsWellFormedHostIp4A(first, afterLast) != 0 {
        hostType = URI_HOST_TYPE_IP4;
    } else {
        hostType = URI_HOST_TYPE_REGNAME;
    }
    return uriInternalSetHostMmA(uri, hostType, first, afterLast, memory);
}
#[no_mangle]
pub unsafe extern "C" fn uriSetHostAutoA(
    mut uri: *mut UriUriA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return uriSetHostAutoMmA(
        uri,
        first,
        afterLast,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriSetHostAutoMmW(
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
    if php_zend_type_core::ptr_is_absent(first.is_null()) || first >= afterLast {
        return uriSetHostRegNameMmW(uri, first, afterLast, memory);
    }
    let mut hostType: UriHostType = URI_HOST_TYPE_IP4;
    if *first.offset(0 as ::core::ffi::c_int as isize) == '[' as i32 {
        if (afterLast.offset_from(first) as ::core::ffi::c_long)
            < 2 as ::core::ffi::c_long
            || *afterLast.offset(-(1 as ::core::ffi::c_int) as isize) != ']' as i32
        {
            return URI_ERROR_SYNTAX;
        }
        first = first.offset(1);
        afterLast = afterLast.offset(-1);
        if first >= afterLast {
            return URI_ERROR_SYNTAX;
        }
        match *first.offset(0 as ::core::ffi::c_int as isize) {
            118 | 86 => {
                hostType = URI_HOST_TYPE_IPFUTURE;
            }
            _ => {
                hostType = URI_HOST_TYPE_IP6;
            }
        }
    } else if uriIsWellFormedHostIp4W(first, afterLast) != 0 {
        hostType = URI_HOST_TYPE_IP4;
    } else {
        hostType = URI_HOST_TYPE_REGNAME;
    }
    return uriInternalSetHostMmW(uri, hostType, first, afterLast, memory);
}
#[no_mangle]
pub unsafe extern "C" fn uriSetHostAutoW(
    mut uri: *mut UriUriW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> ::core::ffi::c_int {
    return uriSetHostAutoMmW(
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
