extern "C" {
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn uriHasHostA(uri: *const UriUriA) -> UriBool;
    fn uriHasHostW(uri: *const UriUriW) -> UriBool;
    fn uriRangeEqualsA(a: *const UriTextRangeA, b: *const UriTextRangeA) -> bool;
    fn uriRangeEqualsW(a: *const UriTextRangeW, b: *const UriTextRangeW) -> bool;
}
pub type UriBool = ::core::ffi::c_int;
pub type size_t = usize;
pub type wchar_t = i32;
pub type UriIp4Struct = php_zend_layout::Uriip4struct;
pub type UriIp4 = UriIp4Struct;
pub type UriIp6Struct = php_zend_layout::Uriip6struct;
pub type UriIp6 = UriIp6Struct;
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
#[no_mangle]
pub unsafe extern "C" fn uriEqualsUriA(
    mut a: *const UriUriA,
    mut b: *const UriUriA,
) -> UriBool {
    if php_zend_type_core::ptr_is_absent(a.is_null()) || php_zend_type_core::ptr_is_absent(b.is_null()) {
        return if php_zend_type_core::ptr_is_absent(a.is_null()) && php_zend_type_core::ptr_is_absent(b.is_null()) { URI_TRUE } else { URI_FALSE };
    }
    if !uriRangeEqualsA(&raw const (*a).scheme, &raw const (*b).scheme) {
        return URI_FALSE;
    }
    if uriHasHostA(a) == 0 && (*a).absolutePath != (*b).absolutePath {
        return URI_FALSE;
    }
    if !uriRangeEqualsA(&raw const (*a).userInfo, &raw const (*b).userInfo) {
        return URI_FALSE;
    }
    if ((*a).hostData.ip4 == NULL as *mut UriIp4) as ::core::ffi::c_int
        != ((*b).hostData.ip4 == NULL as *mut UriIp4) as ::core::ffi::c_int
        || ((*a).hostData.ip6 == NULL as *mut UriIp6) as ::core::ffi::c_int
            != ((*b).hostData.ip6 == NULL as *mut UriIp6) as ::core::ffi::c_int
        || ((*a).hostData.ipFuture.first == NULL as *const ::core::ffi::c_char)
            as ::core::ffi::c_int
            != ((*b).hostData.ipFuture.first == NULL as *const ::core::ffi::c_char)
                as ::core::ffi::c_int
    {
        return URI_FALSE;
    }
    if php_zend_type_core::ptr_is_present((*a).hostData.ip4.is_null()) {
        if memcmp(
            &raw mut (*(*a).hostData.ip4).data as *mut ::core::ffi::c_uchar
                as *const ::core::ffi::c_void,
            &raw mut (*(*b).hostData.ip4).data as *mut ::core::ffi::c_uchar
                as *const ::core::ffi::c_void,
            4 as size_t,
        ) != 0
        {
            return URI_FALSE;
        }
    }
    if php_zend_type_core::ptr_is_present((*a).hostData.ip6.is_null()) {
        if memcmp(
            &raw mut (*(*a).hostData.ip6).data as *mut ::core::ffi::c_uchar
                as *const ::core::ffi::c_void,
            &raw mut (*(*b).hostData.ip6).data as *mut ::core::ffi::c_uchar
                as *const ::core::ffi::c_void,
            16 as size_t,
        ) != 0
        {
            return URI_FALSE;
        }
    }
    if php_zend_type_core::ptr_is_present((*a).hostData.ipFuture.first.is_null()) {
        if !uriRangeEqualsA(
            &raw const (*a).hostData.ipFuture,
            &raw const (*b).hostData.ipFuture,
        ) {
            return URI_FALSE;
        }
    }
    if php_zend_type_core::ptr_is_absent((*a).hostData.ip4.is_null()) && php_zend_type_core::ptr_is_absent((*a).hostData.ip6.is_null())
        && php_zend_type_core::ptr_is_absent((*a).hostData.ipFuture.first.is_null())
    {
        if !uriRangeEqualsA(&raw const (*a).hostText, &raw const (*b).hostText) {
            return URI_FALSE;
        }
    }
    if !uriRangeEqualsA(&raw const (*a).portText, &raw const (*b).portText) {
        return URI_FALSE;
    }
    if ((*a).pathHead == NULL as *mut UriPathSegmentA) as ::core::ffi::c_int
        != ((*b).pathHead == NULL as *mut UriPathSegmentA) as ::core::ffi::c_int
    {
        return URI_FALSE;
    }
    if php_zend_type_core::ptr_is_present((*a).pathHead.is_null()) {
        let mut walkA: *mut UriPathSegmentA = (*a).pathHead;
        let mut walkB: *mut UriPathSegmentA = (*b).pathHead;
        loop {
            if !uriRangeEqualsA(&raw mut (*walkA).text, &raw mut (*walkB).text) {
                return URI_FALSE;
            }
            if ((*walkA).next == NULL as *mut UriPathSegmentStructA)
                as ::core::ffi::c_int
                != ((*walkB).next == NULL as *mut UriPathSegmentStructA)
                    as ::core::ffi::c_int
            {
                return URI_FALSE;
            }
            walkA = (*walkA).next as *mut UriPathSegmentA;
            walkB = (*walkB).next as *mut UriPathSegmentA;
            if php_zend_type_core::ptr_is_absent(walkA.is_null()) {
                break;
            }
        }
    }
    if !uriRangeEqualsA(&raw const (*a).query, &raw const (*b).query) {
        return URI_FALSE;
    }
    if !uriRangeEqualsA(&raw const (*a).fragment, &raw const (*b).fragment) {
        return URI_FALSE;
    }
    return URI_TRUE;
}
#[no_mangle]
pub unsafe extern "C" fn uriEqualsUriW(
    mut a: *const UriUriW,
    mut b: *const UriUriW,
) -> UriBool {
    if php_zend_type_core::ptr_is_absent(a.is_null()) || php_zend_type_core::ptr_is_absent(b.is_null()) {
        return if php_zend_type_core::ptr_is_absent(a.is_null()) && php_zend_type_core::ptr_is_absent(b.is_null()) { URI_TRUE } else { URI_FALSE };
    }
    if !uriRangeEqualsW(&raw const (*a).scheme, &raw const (*b).scheme) {
        return URI_FALSE;
    }
    if uriHasHostW(a) == 0 && (*a).absolutePath != (*b).absolutePath {
        return URI_FALSE;
    }
    if !uriRangeEqualsW(&raw const (*a).userInfo, &raw const (*b).userInfo) {
        return URI_FALSE;
    }
    if ((*a).hostData.ip4 == NULL_0 as *mut UriIp4) as ::core::ffi::c_int
        != ((*b).hostData.ip4 == NULL_0 as *mut UriIp4) as ::core::ffi::c_int
        || ((*a).hostData.ip6 == NULL_0 as *mut UriIp6) as ::core::ffi::c_int
            != ((*b).hostData.ip6 == NULL_0 as *mut UriIp6) as ::core::ffi::c_int
        || ((*a).hostData.ipFuture.first == NULL_0 as *const wchar_t)
            as ::core::ffi::c_int
            != ((*b).hostData.ipFuture.first == NULL_0 as *const wchar_t)
                as ::core::ffi::c_int
    {
        return URI_FALSE;
    }
    if php_zend_type_core::ptr_is_present((*a).hostData.ip4.is_null()) {
        if memcmp(
            &raw mut (*(*a).hostData.ip4).data as *mut ::core::ffi::c_uchar
                as *const ::core::ffi::c_void,
            &raw mut (*(*b).hostData.ip4).data as *mut ::core::ffi::c_uchar
                as *const ::core::ffi::c_void,
            4 as size_t,
        ) != 0
        {
            return URI_FALSE;
        }
    }
    if php_zend_type_core::ptr_is_present((*a).hostData.ip6.is_null()) {
        if memcmp(
            &raw mut (*(*a).hostData.ip6).data as *mut ::core::ffi::c_uchar
                as *const ::core::ffi::c_void,
            &raw mut (*(*b).hostData.ip6).data as *mut ::core::ffi::c_uchar
                as *const ::core::ffi::c_void,
            16 as size_t,
        ) != 0
        {
            return URI_FALSE;
        }
    }
    if php_zend_type_core::ptr_is_present((*a).hostData.ipFuture.first.is_null()) {
        if !uriRangeEqualsW(
            &raw const (*a).hostData.ipFuture,
            &raw const (*b).hostData.ipFuture,
        ) {
            return URI_FALSE;
        }
    }
    if php_zend_type_core::ptr_is_absent((*a).hostData.ip4.is_null()) && php_zend_type_core::ptr_is_absent((*a).hostData.ip6.is_null())
        && php_zend_type_core::ptr_is_absent((*a).hostData.ipFuture.first.is_null())
    {
        if !uriRangeEqualsW(&raw const (*a).hostText, &raw const (*b).hostText) {
            return URI_FALSE;
        }
    }
    if !uriRangeEqualsW(&raw const (*a).portText, &raw const (*b).portText) {
        return URI_FALSE;
    }
    if ((*a).pathHead == NULL_0 as *mut UriPathSegmentW) as ::core::ffi::c_int
        != ((*b).pathHead == NULL_0 as *mut UriPathSegmentW) as ::core::ffi::c_int
    {
        return URI_FALSE;
    }
    if php_zend_type_core::ptr_is_present((*a).pathHead.is_null()) {
        let mut walkA: *mut UriPathSegmentW = (*a).pathHead;
        let mut walkB: *mut UriPathSegmentW = (*b).pathHead;
        loop {
            if !uriRangeEqualsW(&raw mut (*walkA).text, &raw mut (*walkB).text) {
                return URI_FALSE;
            }
            if ((*walkA).next == NULL_0 as *mut UriPathSegmentStructW)
                as ::core::ffi::c_int
                != ((*walkB).next == NULL_0 as *mut UriPathSegmentStructW)
                    as ::core::ffi::c_int
            {
                return URI_FALSE;
            }
            walkA = (*walkA).next as *mut UriPathSegmentW;
            walkB = (*walkB).next as *mut UriPathSegmentW;
            if php_zend_type_core::ptr_is_absent(walkA.is_null()) {
                break;
            }
        }
    }
    if !uriRangeEqualsW(&raw const (*a).query, &raw const (*b).query) {
        return URI_FALSE;
    }
    if !uriRangeEqualsW(&raw const (*a).fragment, &raw const (*b).fragment) {
        return URI_FALSE;
    }
    return URI_TRUE;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
