extern "C" {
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
pub const URI_FALSE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn uriIsWellFormedHostRegNameA(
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
            | 42 | 43 | 44 | 59 | 61 => {}
            _ => return URI_FALSE,
        }
        first = first.offset(1);
    }
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriSetHostRegNameMmA(
    mut uri: *mut UriUriA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    return uriInternalSetHostMmA(uri, URI_HOST_TYPE_REGNAME, first, afterLast, memory);
}
#[no_mangle]
pub unsafe extern "C" fn uriSetHostRegNameA(
    mut uri: *mut UriUriA,
    mut first: *const ::core::ffi::c_char,
    mut afterLast: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    return uriSetHostRegNameMmA(
        uri,
        first,
        afterLast,
        ::core::ptr::null_mut::<UriMemoryManager>(),
    );
}
#[no_mangle]
pub unsafe extern "C" fn uriIsWellFormedHostRegNameW(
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
            | 42 | 43 | 44 | 59 | 61 => {}
            _ => return URI_FALSE,
        }
        first = first.offset(1);
    }
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriSetHostRegNameMmW(
    mut uri: *mut UriUriW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
    mut memory: *mut UriMemoryManager,
) -> ::core::ffi::c_int {
    return uriInternalSetHostMmW(uri, URI_HOST_TYPE_REGNAME, first, afterLast, memory);
}
#[no_mangle]
pub unsafe extern "C" fn uriSetHostRegNameW(
    mut uri: *mut UriUriW,
    mut first: *const wchar_t,
    mut afterLast: *const wchar_t,
) -> ::core::ffi::c_int {
    return uriSetHostRegNameMmW(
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
