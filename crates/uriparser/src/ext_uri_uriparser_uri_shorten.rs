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










pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
