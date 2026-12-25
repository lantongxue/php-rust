extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
}
pub type __builtin_va_list = [__va_list_tag; 1];
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list_tag {
    pub gp_offset: ::core::ffi::c_uint,
    pub fp_offset: ::core::ffi::c_uint,
    pub overflow_arg_area: *mut ::core::ffi::c_void,
    pub reg_save_area: *mut ::core::ffi::c_void,
}
pub type size_t = usize;
pub type __gnuc_va_list = __builtin_va_list;
pub type va_list = __gnuc_va_list;
pub type lxb_char_t = ::core::ffi::c_uchar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_str_t {
    pub data: *mut lxb_char_t,
    pub length: size_t,
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const LXB_PRINT_ERROR: size_t = -(1 as ::core::ffi::c_int) as size_t;
#[no_mangle]
pub unsafe extern "C" fn lexbor_printf_size(
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> size_t {
    let mut ret: size_t = 0;
    let mut va: ::core::ffi::VaList<'_>;
    va = args.clone();
    ret = lexbor_vprintf_size(format, va);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_vprintf_size(
    mut format: *const ::core::ffi::c_char,
    mut va: ::core::ffi::VaList<'_>,
) -> size_t {
    let mut c: ::core::ffi::c_char = 0;
    let mut begin: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut cdata: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut size: size_t = 0;
    let mut str: *mut lexbor_str_t = ::core::ptr::null_mut::<lexbor_str_t>();
    begin = format;
    size = 0 as size_t;
    loop {
        c = *format;
        if c as ::core::ffi::c_int == '%' as i32 {
            c = *format.offset(1 as ::core::ffi::c_int as isize);
            match c as ::core::ffi::c_int {
                0 => {
                    return size
                        .wrapping_add(
                            format.offset_from(begin) as ::core::ffi::c_long as size_t,
                        )
                        .wrapping_add(1 as size_t);
                }
                115 => {
                    cdata = va.next_arg::<*const ::core::ffi::c_char>();
                    size = size
                        .wrapping_add(
                            (format.offset_from(begin) as ::core::ffi::c_long as size_t)
                                .wrapping_add(strlen(cdata)),
                        );
                }
                83 => {
                    str = va.next_arg::<*mut lexbor_str_t>();
                    size = size
                        .wrapping_add(
                            (format.offset_from(begin) as ::core::ffi::c_long as size_t)
                                .wrapping_add((*str).length),
                        );
                }
                37 => {
                    size = size
                        .wrapping_add(
                            (format.offset_from(begin) as ::core::ffi::c_long
                                + 1 as ::core::ffi::c_long) as size_t,
                        );
                }
                _ => return LXB_PRINT_ERROR,
            }
            format = format.offset(1);
            begin = format.offset(1 as ::core::ffi::c_int as isize);
        } else if c as ::core::ffi::c_int == '\0' as i32 {
            return size
                .wrapping_add(format.offset_from(begin) as ::core::ffi::c_long as size_t)
        }
        format = format.offset(1);
    };
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_sprintf(
    mut dst: *mut lxb_char_t,
    mut size: size_t,
    mut format: *const ::core::ffi::c_char,
    mut args: ...
) -> size_t {
    let mut ret: size_t = 0;
    let mut va: ::core::ffi::VaList<'_>;
    va = args.clone();
    ret = lexbor_vsprintf(dst, size, format, va);
    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_vsprintf(
    mut dst: *mut lxb_char_t,
    mut size: size_t,
    mut format: *const ::core::ffi::c_char,
    mut va: ::core::ffi::VaList<'_>,
) -> size_t {
    let mut c: ::core::ffi::c_char = 0;
    let mut begin: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut cdata: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut end: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut start: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut str: *mut lexbor_str_t = ::core::ptr::null_mut::<lexbor_str_t>();
    begin = format;
    start = dst;
    end = dst.offset(size as isize);
    loop {
        c = *format;
        if c as ::core::ffi::c_int == '%' as i32 {
            c = *format.offset(1 as ::core::ffi::c_int as isize);
            match c as ::core::ffi::c_int {
                0 => {
                    size = (format.offset_from(begin) as ::core::ffi::c_long
                        + 1 as ::core::ffi::c_long) as size_t;
                    if (end.offset_from(dst) as ::core::ffi::c_long as size_t) < size {
                        return end.offset_from(dst) as ::core::ffi::c_long as size_t;
                    }
                    memcpy(
                        dst as *mut ::core::ffi::c_void,
                        begin as *const ::core::ffi::c_void,
                        size,
                    );
                    dst = dst.offset(size as isize);
                    break;
                }
                115 => {
                    size = format.offset_from(begin) as ::core::ffi::c_long as size_t;
                    if (end.offset_from(dst) as ::core::ffi::c_long as size_t) < size {
                        return end.offset_from(dst) as ::core::ffi::c_long as size_t;
                    }
                    memcpy(
                        dst as *mut ::core::ffi::c_void,
                        begin as *const ::core::ffi::c_void,
                        size,
                    );
                    dst = dst.offset(size as isize);
                    cdata = va.next_arg::<*const ::core::ffi::c_char>();
                    size = strlen(cdata);
                    if (end.offset_from(dst) as ::core::ffi::c_long as size_t) < size {
                        return end.offset_from(dst) as ::core::ffi::c_long as size_t;
                    }
                    memcpy(
                        dst as *mut ::core::ffi::c_void,
                        cdata as *const ::core::ffi::c_void,
                        size,
                    );
                    dst = dst.offset(size as isize);
                }
                83 => {
                    size = format.offset_from(begin) as ::core::ffi::c_long as size_t;
                    if (end.offset_from(dst) as ::core::ffi::c_long as size_t) < size {
                        return end.offset_from(dst) as ::core::ffi::c_long as size_t;
                    }
                    memcpy(
                        dst as *mut ::core::ffi::c_void,
                        begin as *const ::core::ffi::c_void,
                        size,
                    );
                    dst = dst.offset(size as isize);
                    str = va.next_arg::<*mut lexbor_str_t>();
                    if (end.offset_from(dst) as ::core::ffi::c_long as size_t)
                        < (*str).length
                    {
                        return end.offset_from(dst) as ::core::ffi::c_long as size_t;
                    }
                    memcpy(
                        dst as *mut ::core::ffi::c_void,
                        (*str).data as *const ::core::ffi::c_void,
                        (*str).length,
                    );
                    dst = dst.offset((*str).length as isize);
                }
                37 => {
                    size = (format.offset_from(begin) as ::core::ffi::c_long
                        + 1 as ::core::ffi::c_long) as size_t;
                    if (end.offset_from(dst) as ::core::ffi::c_long as size_t) < size {
                        return end.offset_from(dst) as ::core::ffi::c_long as size_t;
                    }
                    memcpy(
                        dst as *mut ::core::ffi::c_void,
                        begin as *const ::core::ffi::c_void,
                        size,
                    );
                    dst = dst.offset(size as isize);
                }
                _ => return LXB_PRINT_ERROR,
            }
            format = format.offset(1);
            begin = format.offset(1 as ::core::ffi::c_int as isize);
        } else if c as ::core::ffi::c_int == '\0' as i32 {
            size = format.offset_from(begin) as ::core::ffi::c_long as size_t;
            if (end.offset_from(dst) as ::core::ffi::c_long as size_t) < size {
                return end.offset_from(dst) as ::core::ffi::c_long as size_t;
            }
            memcpy(
                dst as *mut ::core::ffi::c_void,
                begin as *const ::core::ffi::c_void,
                size,
            );
            dst = dst.offset(size as isize);
            break;
        }
        format = format.offset(1);
    }
    if php_zend_type_core::value_is_positive(end.offset_from(dst) as ::core::ffi::c_long) {
        *dst = '\0' as i32 as lxb_char_t;
    }
    return dst.offset_from(start) as ::core::ffi::c_long as size_t;
}
