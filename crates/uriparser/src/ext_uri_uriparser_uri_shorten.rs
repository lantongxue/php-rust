use crate::ext_uri_uriparser_uri_memory::defaultMemoryManager;
use crate::ext_uri_uriparser_uri_common::uriConstPwdA;
use crate::ext_uri_uriparser_uri_common::uriResetUriA;
use crate::ext_uri_uriparser_uri_common::uriResetUriW;
use php_zend_helpers::sys::{memcmp};
use crate::ext_uri_uriparser_uri_common::uriConstParentA;
extern "C" {
    fn uriFreeUriMembersMmA(
        uri: *mut UriUriA,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriRangeEqualsW(a: *const UriTextRangeW, b: *const UriTextRangeW) -> bool;
    fn uriRangeEqualsA(a: *const UriTextRangeA, b: *const UriTextRangeA) -> bool;
    fn uriMemoryManagerIsComplete(memory: *const UriMemoryManager) -> UriBool;
    fn uriFreeUriMembersMmW(
        uri: *mut UriUriW,
        memory: *mut UriMemoryManager,
    ) -> ::core::ffi::c_int;
    fn uriFixAmbiguityW(uri: *mut UriUriW, memory: *mut UriMemoryManager) -> UriBool;
    fn uriFixAmbiguityA(uri: *mut UriUriA, memory: *mut UriMemoryManager) -> UriBool;
    fn uriCopyPathW(
        dest: *mut UriUriW,
        source: *const UriUriW,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    fn uriCopyPathA(
        dest: *mut UriUriA,
        source: *const UriUriA,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    fn uriCopyAuthorityW(
        dest: *mut UriUriW,
        source: *const UriUriW,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    fn uriCopyAuthorityA(
        dest: *mut UriUriA,
        source: *const UriUriA,
        memory: *mut UriMemoryManager,
    ) -> UriBool;
    static uriConstPwdW: *const wchar_t;
    static uriConstParentW: *const wchar_t;
}
pub type UriBool = ::core::ffi::c_int;
pub type size_t = usize;
pub type wchar_t = i32;
pub type UriIp4Struct = php_zend_layout::Uriip4struct;
pub type UriIp4 = UriIp4Struct;
pub type UriIp6Struct = php_zend_layout::Uriip6struct;
pub type UriIp6 = UriIp6Struct;
pub type UriMemoryManagerStruct = php_zend_layout::NominalUriMemoryManager;
pub type UriFuncFree = php_zend_layout::UriFuncFree<UriMemoryManagerStruct>;
pub type UriFuncReallocarray = php_zend_layout::UriFuncReallocarray<UriMemoryManagerStruct>;
pub type UriFuncRealloc = php_zend_layout::UriFuncRealloc<UriMemoryManagerStruct>;
pub type UriFuncCalloc = php_zend_layout::UriFuncCalloc<UriMemoryManagerStruct>;
pub type UriFuncMalloc = php_zend_layout::UriFuncMalloc<UriMemoryManagerStruct>;
pub type UriMemoryManager = UriMemoryManagerStruct;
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
pub const URI_ERROR_REMOVEBASE_REL_BASE: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const URI_ERROR_REMOVEBASE_REL_SOURCE: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
#[inline]
unsafe fn uriAppendSegmentA(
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
unsafe fn uriEqualsAuthorityA(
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



#[inline]
unsafe fn uriAppendSegmentW(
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
unsafe fn uriEqualsAuthorityW(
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



pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
