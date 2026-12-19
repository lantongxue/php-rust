extern "C" {
    fn strpbrk(
        __s: *const ::core::ffi::c_char,
        __accept: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
}
pub type size_t = usize;
#[no_mangle]
pub unsafe extern "C" fn php_odbc_connstr_is_quoted(
    mut str: *const ::core::ffi::c_char,
) -> bool {
    if *str.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != '{' as i32
    {
        return false_0 != 0;
    }
    let mut length: size_t = strlen(str);
    let mut i: size_t = 0 as size_t;
    while i < length {
        if *str.offset(i as isize) as ::core::ffi::c_int == '}' as i32
            && *str.offset(i.wrapping_add(1 as size_t) as isize) as ::core::ffi::c_int
                == '}' as i32
        {
            i = i.wrapping_add(1);
        } else if *str.offset(i as isize) as ::core::ffi::c_int == '}' as i32 {
            return *str.offset(i.wrapping_add(1 as size_t) as isize)
                as ::core::ffi::c_int == '\0' as i32
        }
        i = i.wrapping_add(1);
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn php_odbc_connstr_should_quote(
    mut str: *const ::core::ffi::c_char,
) -> bool {
    return !strpbrk(str, b"[]{}(),;?*=!@ \0" as *const u8 as *const ::core::ffi::c_char)
        .is_null();
}
#[no_mangle]
pub unsafe extern "C" fn php_odbc_connstr_estimate_quote_length(
    mut in_str: *const ::core::ffi::c_char,
) -> size_t {
    return strlen(in_str).wrapping_mul(2 as size_t).wrapping_add(3 as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn php_odbc_connstr_quote(
    mut out_str: *mut ::core::ffi::c_char,
    mut in_str: *const ::core::ffi::c_char,
    mut out_str_size: size_t,
) -> size_t {
    let fresh0 = out_str;
    out_str = out_str.offset(1);
    *fresh0 = '{' as i32 as ::core::ffi::c_char;
    out_str_size = out_str_size.wrapping_sub(1);
    while out_str_size > 2 as size_t {
        if *in_str as ::core::ffi::c_int == '\0' as i32 {
            break;
        }
        if *in_str as ::core::ffi::c_int == '}' as i32
            && out_str_size.wrapping_sub(1 as size_t) > 2 as size_t
        {
            let fresh1 = out_str;
            out_str = out_str.offset(1);
            *fresh1 = '}' as i32 as ::core::ffi::c_char;
            let fresh2 = in_str;
            in_str = in_str.offset(1);
            let fresh3 = out_str;
            out_str = out_str.offset(1);
            *fresh3 = *fresh2;
            out_str_size = out_str_size.wrapping_sub(2 as size_t);
        } else {
            if *in_str as ::core::ffi::c_int == '}' as i32 {
                break;
            }
            let fresh4 = in_str;
            in_str = in_str.offset(1);
            let fresh5 = out_str;
            out_str = out_str.offset(1);
            *fresh5 = *fresh4;
            out_str_size = out_str_size.wrapping_sub(1);
        }
    }
    let fresh6 = out_str;
    out_str = out_str.offset(1);
    *fresh6 = '}' as i32 as ::core::ffi::c_char;
    let fresh7 = out_str;
    out_str = out_str.offset(1);
    *fresh7 = '\0' as i32 as ::core::ffi::c_char;
    out_str_size = out_str_size.wrapping_sub(2 as size_t);
    return strlen(in_str);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
