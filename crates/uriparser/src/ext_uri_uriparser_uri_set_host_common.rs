use crate::ext_uri_uriparser_uri_common::uriCopyRangeAsNeededA;
use crate::ext_uri_uriparser_uri_common::uriCopyRangeAsNeededW;
use crate::ext_uri_uriparser_uri_common::uriEnsureThatPathIsNotMistakenForHostA;
use crate::ext_uri_uriparser_uri_common::uriEnsureThatPathIsNotMistakenForHostW;
use crate::ext_uri_uriparser_uri_common::uriHasHostW;
use crate::ext_uri_uriparser_uri_memory::uriMemoryManagerIsComplete;
use crate::ext_uri_uriparser_uri_normalize::uriMakeOwnerMmA;
use crate::ext_uri_uriparser_uri_normalize::uriMakeOwnerMmW;
use crate::ext_uri_uriparser_uri_set_host_ip4::uriIsWellFormedHostIp4A;
use crate::ext_uri_uriparser_uri_set_host_ip4::uriIsWellFormedHostIp4W;
use crate::ext_uri_uriparser_uri_set_host_ip6::uriIsWellFormedHostIp6MmA;
use crate::ext_uri_uriparser_uri_set_host_ip6::uriIsWellFormedHostIp6MmW;
use crate::ext_uri_uriparser_uri_set_host_ip6::uriParseIpSixAddressMmA;
use crate::ext_uri_uriparser_uri_set_host_ip6::uriParseIpSixAddressMmW;
use crate::ext_uri_uriparser_uri_set_host_ip_future::uriIsWellFormedHostIpFutureMmA;
use crate::ext_uri_uriparser_uri_set_host_ip_future::uriIsWellFormedHostIpFutureMmW;
use crate::ext_uri_uriparser_uri_memory::defaultMemoryManager;
use crate::ext_uri_uriparser_uri_common::uriHasHostA;
use crate::ext_uri_uriparser_uri_ip4::uriParseIpFourAddressA;
use crate::ext_uri_uriparser_uri_ip4::uriParseIpFourAddressW;
use crate::ext_uri_uriparser_uri_set_host_reg_name::uriIsWellFormedHostRegNameA;
use crate::ext_uri_uriparser_uri_set_host_reg_name::uriIsWellFormedHostRegNameW;
unsafe extern "C" {
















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
pub type UriHostTypeEnum = ::core::ffi::c_uint;
pub const URI_HOST_TYPE_REGNAME: UriHostTypeEnum = 3;
pub const URI_HOST_TYPE_IPFUTURE: UriHostTypeEnum = 2;
pub const URI_HOST_TYPE_IP6: UriHostTypeEnum = 1;
pub const URI_HOST_TYPE_IP4: UriHostTypeEnum = 0;
pub type UriHostType = UriHostTypeEnum;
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
pub const URI_ERROR_SYNTAX: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const URI_ERROR_NULL: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const URI_ERROR_MALLOC: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const URI_ERROR_MEMORY_MANAGER_INCOMPLETE: ::core::ffi::c_int = 10
    as ::core::ffi::c_int;
pub const URI_ERROR_SETHOST_USERINFO_SET: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const URI_ERROR_SETHOST_PORT_SET: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub fn uriInternalSetHostMmA(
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
        memory = defaultMemoryManager.as_ptr();
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    if php_zend_type_core::ptr_is_absent(first.is_null()) {
        if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(uri).userInfo.first.is_null()) {
            return URI_ERROR_SETHOST_USERINFO_SET
        } else if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(uri).portText.first.is_null()) {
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
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(uri).hostData.ipFuture.first.is_null()) {
        php_zend_helpers::ptr_mut(uri).hostText.first = ::core::ptr::null::<::core::ffi::c_char>();
        php_zend_helpers::ptr_mut(uri).hostText.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
        if php_zend_helpers::ptr_mut(uri).owner == URI_TRUE
            && php_zend_helpers::ptr_mut(uri).hostData.ipFuture.first != php_zend_helpers::ptr_mut(uri).hostData.ipFuture.afterLast
        {
            (php_zend_helpers::ptr_read(memory))
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                php_zend_helpers::ptr_mut(uri).hostData.ipFuture.first as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
            );
        }
        php_zend_helpers::ptr_mut(uri).hostData.ipFuture.first = ::core::ptr::null::<::core::ffi::c_char>();
        php_zend_helpers::ptr_mut(uri).hostData.ipFuture.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
    } else if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(uri).hostText.first.is_null()) {
        if php_zend_helpers::ptr_mut(uri).owner == URI_TRUE && php_zend_helpers::ptr_mut(uri).hostText.first != php_zend_helpers::ptr_mut(uri).hostText.afterLast
        {
            (php_zend_helpers::ptr_read(memory))
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                php_zend_helpers::ptr_mut(uri).hostText.first as *mut ::core::ffi::c_char
                    as *mut ::core::ffi::c_void,
            );
        }
        php_zend_helpers::ptr_mut(uri).hostText.first = ::core::ptr::null::<::core::ffi::c_char>();
        php_zend_helpers::ptr_mut(uri).hostText.afterLast = ::core::ptr::null::<::core::ffi::c_char>();
    }
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(uri).hostData.ip4.is_null()) {
        (php_zend_helpers::ptr_read(memory))
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            php_zend_helpers::ptr_mut(uri).hostData.ip4 as *mut ::core::ffi::c_void,
        );
        php_zend_helpers::ptr_mut(uri).hostData.ip4 = ::core::ptr::null_mut::<UriIp4>();
    } else if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(uri).hostData.ip6.is_null()) {
        (php_zend_helpers::ptr_read(memory))
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            php_zend_helpers::ptr_mut(uri).hostData.ip6 as *mut ::core::ffi::c_void,
        );
        php_zend_helpers::ptr_mut(uri).hostData.ip6 = ::core::ptr::null_mut::<UriIp6>();
    }
    if php_zend_type_core::ptr_is_absent(first.is_null()) {
        if hadHostBefore == URI_TRUE {
            if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(uri).pathHead.is_null()) {
                php_zend_helpers::ptr_mut(uri).absolutePath = URI_TRUE as UriBool;
            }
            let success: UriBool = uriEnsureThatPathIsNotMistakenForHostA(uri, memory)
                as UriBool;
            return if success == URI_TRUE { URI_SUCCESS } else { URI_ERROR_MALLOC };
        }
        return URI_SUCCESS;
    }
    if php_zend_helpers::ptr_mut(uri).owner == URI_FALSE {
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
    if uriCopyRangeAsNeededA(&raw mut php_zend_helpers::ptr_mut(uri).hostText, &raw mut sourceRange, memory)
        == URI_FALSE
    {
        return URI_ERROR_MALLOC;
    }
    php_zend_helpers::ptr_mut(uri).absolutePath = URI_FALSE as UriBool;
    match hostType as ::core::ffi::c_uint {
        0 => {
            php_zend_helpers::ptr_mut(uri).hostData.ip4 = (php_zend_helpers::ptr_read(memory))
                .malloc
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                ::core::mem::size_of::<UriIp4>() as size_t,
            ) as *mut UriIp4;
            if php_zend_type_core::ptr_is_absent(php_zend_helpers::ptr_mut(uri).hostData.ip4.is_null()) {
                return URI_ERROR_MALLOC;
            }
            let res_2: ::core::ffi::c_int = uriParseIpFourAddressA(
                &raw mut php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(uri).hostData.ip4).data as *mut ::core::ffi::c_uchar,
                first,
                afterLast,
            ) as ::core::ffi::c_int;
        }
        1 => {
            php_zend_helpers::ptr_mut(uri).hostData.ip6 = (php_zend_helpers::ptr_read(memory))
                .malloc
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                ::core::mem::size_of::<UriIp6>() as size_t,
            ) as *mut UriIp6;
            if php_zend_type_core::ptr_is_absent(php_zend_helpers::ptr_mut(uri).hostData.ip6.is_null()) {
                return URI_ERROR_MALLOC;
            }
            let res_3: ::core::ffi::c_int = uriParseIpSixAddressMmA(
                php_zend_helpers::ptr_mut(uri).hostData.ip6,
                first,
                afterLast,
                memory,
            ) as ::core::ffi::c_int;
            if res_3 != URI_SUCCESS {
                return res_3;
            }
        }
        2 => {
            php_zend_helpers::ptr_mut(uri).hostData.ipFuture.first = php_zend_helpers::ptr_mut(uri).hostText.first;
            php_zend_helpers::ptr_mut(uri).hostData.ipFuture.afterLast = php_zend_helpers::ptr_mut(uri).hostText.afterLast;
        }
        3 | _ => {}
    }
    return URI_SUCCESS;
    }
pub fn uriInternalSetHostMmW(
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
        memory = defaultMemoryManager.as_ptr();
    } else if uriMemoryManagerIsComplete(memory) != URI_TRUE {
        return URI_ERROR_MEMORY_MANAGER_INCOMPLETE
    }
    if php_zend_type_core::ptr_is_absent(first.is_null()) {
        if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(uri).userInfo.first.is_null()) {
            return URI_ERROR_SETHOST_USERINFO_SET
        } else if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(uri).portText.first.is_null()) {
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
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(uri).hostData.ipFuture.first.is_null()) {
        php_zend_helpers::ptr_mut(uri).hostText.first = ::core::ptr::null::<wchar_t>();
        php_zend_helpers::ptr_mut(uri).hostText.afterLast = ::core::ptr::null::<wchar_t>();
        if php_zend_helpers::ptr_mut(uri).owner == URI_TRUE
            && php_zend_helpers::ptr_mut(uri).hostData.ipFuture.first != php_zend_helpers::ptr_mut(uri).hostData.ipFuture.afterLast
        {
            (php_zend_helpers::ptr_read(memory))
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                php_zend_helpers::ptr_mut(uri).hostData.ipFuture.first as *mut wchar_t
                    as *mut ::core::ffi::c_void,
            );
        }
        php_zend_helpers::ptr_mut(uri).hostData.ipFuture.first = ::core::ptr::null::<wchar_t>();
        php_zend_helpers::ptr_mut(uri).hostData.ipFuture.afterLast = ::core::ptr::null::<wchar_t>();
    } else if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(uri).hostText.first.is_null()) {
        if php_zend_helpers::ptr_mut(uri).owner == URI_TRUE && php_zend_helpers::ptr_mut(uri).hostText.first != php_zend_helpers::ptr_mut(uri).hostText.afterLast
        {
            (php_zend_helpers::ptr_read(memory))
                .free
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                php_zend_helpers::ptr_mut(uri).hostText.first as *mut wchar_t as *mut ::core::ffi::c_void,
            );
        }
        php_zend_helpers::ptr_mut(uri).hostText.first = ::core::ptr::null::<wchar_t>();
        php_zend_helpers::ptr_mut(uri).hostText.afterLast = ::core::ptr::null::<wchar_t>();
    }
    if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(uri).hostData.ip4.is_null()) {
        (php_zend_helpers::ptr_read(memory))
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            php_zend_helpers::ptr_mut(uri).hostData.ip4 as *mut ::core::ffi::c_void,
        );
        php_zend_helpers::ptr_mut(uri).hostData.ip4 = ::core::ptr::null_mut::<UriIp4>();
    } else if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(uri).hostData.ip6.is_null()) {
        (php_zend_helpers::ptr_read(memory))
            .free
            .expect(
                "non-null function pointer",
            )(
            memory as *mut UriMemoryManagerStruct,
            php_zend_helpers::ptr_mut(uri).hostData.ip6 as *mut ::core::ffi::c_void,
        );
        php_zend_helpers::ptr_mut(uri).hostData.ip6 = ::core::ptr::null_mut::<UriIp6>();
    }
    if php_zend_type_core::ptr_is_absent(first.is_null()) {
        if hadHostBefore == URI_TRUE {
            if php_zend_type_core::ptr_is_present(php_zend_helpers::ptr_mut(uri).pathHead.is_null()) {
                php_zend_helpers::ptr_mut(uri).absolutePath = URI_TRUE as UriBool;
            }
            let success: UriBool = uriEnsureThatPathIsNotMistakenForHostW(uri, memory)
                as UriBool;
            return if success == URI_TRUE { URI_SUCCESS } else { URI_ERROR_MALLOC };
        }
        return URI_SUCCESS;
    }
    if php_zend_helpers::ptr_mut(uri).owner == URI_FALSE {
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
    if uriCopyRangeAsNeededW(&raw mut php_zend_helpers::ptr_mut(uri).hostText, &raw mut sourceRange, memory)
        == URI_FALSE
    {
        return URI_ERROR_MALLOC;
    }
    php_zend_helpers::ptr_mut(uri).absolutePath = URI_FALSE as UriBool;
    match hostType as ::core::ffi::c_uint {
        0 => {
            php_zend_helpers::ptr_mut(uri).hostData.ip4 = (php_zend_helpers::ptr_read(memory))
                .malloc
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                ::core::mem::size_of::<UriIp4>() as size_t,
            ) as *mut UriIp4;
            if php_zend_type_core::ptr_is_absent(php_zend_helpers::ptr_mut(uri).hostData.ip4.is_null()) {
                return URI_ERROR_MALLOC;
            }
            let res_2: ::core::ffi::c_int = uriParseIpFourAddressW(
                &raw mut php_zend_helpers::ptr_mut(php_zend_helpers::ptr_mut(uri).hostData.ip4).data as *mut ::core::ffi::c_uchar,
                first,
                afterLast,
            ) as ::core::ffi::c_int;
        }
        1 => {
            php_zend_helpers::ptr_mut(uri).hostData.ip6 = (php_zend_helpers::ptr_read(memory))
                .malloc
                .expect(
                    "non-null function pointer",
                )(
                memory as *mut UriMemoryManagerStruct,
                ::core::mem::size_of::<UriIp6>() as size_t,
            ) as *mut UriIp6;
            if php_zend_type_core::ptr_is_absent(php_zend_helpers::ptr_mut(uri).hostData.ip6.is_null()) {
                return URI_ERROR_MALLOC;
            }
            let res_3: ::core::ffi::c_int = uriParseIpSixAddressMmW(
                php_zend_helpers::ptr_mut(uri).hostData.ip6,
                first,
                afterLast,
                memory,
            ) as ::core::ffi::c_int;
            if res_3 != URI_SUCCESS {
                return res_3;
            }
        }
        2 => {
            php_zend_helpers::ptr_mut(uri).hostData.ipFuture.first = php_zend_helpers::ptr_mut(uri).hostText.first;
            php_zend_helpers::ptr_mut(uri).hostData.ipFuture.afterLast = php_zend_helpers::ptr_mut(uri).hostText.afterLast;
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
