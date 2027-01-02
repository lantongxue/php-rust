use php_zend_helpers::OffsetFromExt as _;
pub type size_t = usize;
pub type phar_path_check_result = ::core::ffi::c_uint;
pub const pcr_err_empty_entry: phar_path_check_result = 8;
pub const pcr_err_illegal_char: phar_path_check_result = 7;
pub const pcr_err_star: phar_path_check_result = 6;
pub const pcr_err_back_slash: phar_path_check_result = 5;
pub const pcr_err_curr_dir: phar_path_check_result = 4;
pub const pcr_err_up_dir: phar_path_check_result = 3;
pub const pcr_err_double_slash: phar_path_check_result = 2;
pub const pcr_is_ok: phar_path_check_result = 1;
pub const pcr_use_query: phar_path_check_result = 0;
pub fn phar_path_check(
    mut s: *mut *mut ::core::ffi::c_char,
    mut len: *mut size_t,
    mut error: *mut *const ::core::ffi::c_char,
) -> phar_path_check_result {
    unsafe {
    let mut yych: ::core::ffi::c_uchar = 0;
    let mut yyaccept: ::core::ffi::c_uint = 0;
    let mut current_block: u64;
    let mut p: *const ::core::ffi::c_uchar = *s as *const ::core::ffi::c_uchar;
    let mut m: *const ::core::ffi::c_uchar = ::core::ptr::null::<::core::ffi::c_uchar>();
    if *len == 1 as size_t && *p as ::core::ffi::c_int == '.' as i32 {
        *error = b"current directory reference\0" as *const u8
            as *const ::core::ffi::c_char;
        return pcr_err_curr_dir;
    } else if *len == 2 as size_t
        && *p.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '.' as i32
        && *p.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            == '.' as i32
    {
        *error = b"upper directory reference\0" as *const u8
            as *const ::core::ffi::c_char;
        return pcr_err_up_dir;
    }
    loop {
        yych = 0;
        yyaccept = 0 as ::core::ffi::c_uint;
        (p.offset(*len as isize).c_offset_from(p) as ::core::ffi::c_long)
            < 4 as ::core::ffi::c_long;
        yych = *p;
        if yych as ::core::ffi::c_int <= '[' as i32 {
            if yych as ::core::ffi::c_int <= ')' as i32 {
                if yych as ::core::ffi::c_int <= '\u{c}' as i32 {
                    if yych as ::core::ffi::c_int >= 0x1 as ::core::ffi::c_int {
                        current_block = 1720365736856403255;
                        break;
                    } else {
                        current_block = 15090052786889560393;
                        break;
                    }
                } else if yych as ::core::ffi::c_int <= '\r' as i32 {
                    p = p.offset(1);
                    yych = *p;
                    if yych as ::core::ffi::c_int == '\n' as i32 {
                        current_block = 1720365736856403255;
                        break;
                    } else {
                        current_block = 1496173058576481312;
                        break;
                    }
                } else if yych as ::core::ffi::c_int <= 0x19 as ::core::ffi::c_int {
                    current_block = 1720365736856403255;
                    break;
                }
                current_block = 6921389324290243317;
            } else if yych as ::core::ffi::c_int <= '/' as i32 {
                if yych as ::core::ffi::c_int <= '*' as i32 {
                    p = p.offset(1);
                    *error = b"star\0" as *const u8 as *const ::core::ffi::c_char;
                    return pcr_err_star;
                } else if yych as ::core::ffi::c_int <= '.' as i32 {
                    current_block = 6921389324290243317;
                } else {
                    yyaccept = 0 as ::core::ffi::c_uint;
                    p = p.offset(1);
                    m = p;
                    yych = *m;
                    if yych as ::core::ffi::c_int <= '-' as i32 {
                        continue;
                    }
                    if yych as ::core::ffi::c_int <= '.' as i32 {
                        p = p.offset(1);
                        yych = *p;
                        if yych as ::core::ffi::c_int <= 0 as ::core::ffi::c_int {
                            current_block = 8918230630317123762;
                            break;
                        }
                        if !(yych as ::core::ffi::c_int <= '-' as i32) {
                            if yych as ::core::ffi::c_int <= '.' as i32 {
                                p = p.offset(1);
                                yych = *p;
                                if yych as ::core::ffi::c_int <= 0 as ::core::ffi::c_int {
                                    current_block = 8935013750965100290;
                                    break;
                                }
                                if !(yych as ::core::ffi::c_int != '/' as i32) {
                                    current_block = 8935013750965100290;
                                    break;
                                }
                            } else if yych as ::core::ffi::c_int <= '/' as i32 {
                                current_block = 8918230630317123762;
                                break;
                            }
                        }
                    } else {
                        if !(yych as ::core::ffi::c_int <= '/' as i32) {
                            continue;
                        }
                        p = p.offset(1);
                        *error = b"double slash\0" as *const u8
                            as *const ::core::ffi::c_char;
                        return pcr_err_double_slash;
                    }
                    current_block = 3479413196323096242;
                }
            } else if yych as ::core::ffi::c_int == '?' as i32 {
                p = p.offset(1);
                if **s as ::core::ffi::c_int == '/' as i32 {
                    *s = (*s).offset(1);
                }
                *len = (p.c_offset_from(*s as *const ::core::ffi::c_uchar)
                    as ::core::ffi::c_long - 1 as ::core::ffi::c_long) as size_t;
                *error = ::core::ptr::null::<::core::ffi::c_char>();
                return pcr_use_query;
            } else {
                current_block = 6921389324290243317;
            }
        } else {
            if yych as ::core::ffi::c_int <= 0xec as ::core::ffi::c_int {
                if yych as ::core::ffi::c_int <= 0xc1 as ::core::ffi::c_int {
                    if yych as ::core::ffi::c_int <= '\\' as i32 {
                        p = p.offset(1);
                        *error = b"back-slash\0" as *const u8
                            as *const ::core::ffi::c_char;
                        return pcr_err_back_slash;
                    } else if !(yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int)
                    {
                        current_block = 1720365736856403255;
                        break;
                    }
                    current_block = 6921389324290243317;
                } else if yych as ::core::ffi::c_int <= 0xdf as ::core::ffi::c_int {
                    p = p.offset(1);
                    yych = *p;
                    if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                        current_block = 1496173058576481312;
                        break;
                    }
                    if !(yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int) {
                        current_block = 1496173058576481312;
                        break;
                    }
                    current_block = 6921389324290243317;
                } else if yych as ::core::ffi::c_int <= 0xe0 as ::core::ffi::c_int {
                    yyaccept = 1 as ::core::ffi::c_uint;
                    p = p.offset(1);
                    m = p;
                    yych = *m;
                    if yych as ::core::ffi::c_int <= 0x9f as ::core::ffi::c_int {
                        current_block = 1496173058576481312;
                        break;
                    }
                    if !(yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int) {
                        current_block = 1496173058576481312;
                        break;
                    }
                    current_block = 5661294714298103022;
                } else {
                    current_block = 6084872583764826166;
                }
            } else {
                if yych as ::core::ffi::c_int <= 0xf0 as ::core::ffi::c_int {
                    if yych as ::core::ffi::c_int <= 0xed as ::core::ffi::c_int {
                        yyaccept = 1 as ::core::ffi::c_uint;
                        p = p.offset(1);
                        m = p;
                        yych = *m;
                        if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                            current_block = 1496173058576481312;
                            break;
                        }
                        if !(yych as ::core::ffi::c_int <= 0x9f as ::core::ffi::c_int) {
                            current_block = 1496173058576481312;
                            break;
                        }
                        current_block = 5661294714298103022;
                    } else if yych as ::core::ffi::c_int <= 0xef as ::core::ffi::c_int {
                        current_block = 6084872583764826166;
                    } else {
                        yyaccept = 1 as ::core::ffi::c_uint;
                        p = p.offset(1);
                        m = p;
                        yych = *m;
                        if yych as ::core::ffi::c_int <= 0x8f as ::core::ffi::c_int {
                            current_block = 1496173058576481312;
                            break;
                        }
                        if !(yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int) {
                            current_block = 1496173058576481312;
                            break;
                        }
                        current_block = 11549635604540527759;
                    }
                } else {
                    if yych as ::core::ffi::c_int <= 0xf3 as ::core::ffi::c_int {
                        yyaccept = 1 as ::core::ffi::c_uint;
                        p = p.offset(1);
                        m = p;
                        yych = *m;
                        if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                            current_block = 1496173058576481312;
                            break;
                        }
                        if !(yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int) {
                            current_block = 1496173058576481312;
                            break;
                        }
                    } else {
                        if !(yych as ::core::ffi::c_int <= 0xf4 as ::core::ffi::c_int) {
                            current_block = 1720365736856403255;
                            break;
                        }
                        yyaccept = 1 as ::core::ffi::c_uint;
                        p = p.offset(1);
                        m = p;
                        yych = *m;
                        if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                            current_block = 1496173058576481312;
                            break;
                        }
                        if !(yych as ::core::ffi::c_int <= 0x8f as ::core::ffi::c_int) {
                            current_block = 1496173058576481312;
                            break;
                        }
                    }
                    current_block = 11549635604540527759;
                }
                match current_block {
                    6084872583764826166 => {}
                    5661294714298103022 => {}
                    _ => {
                        p = p.offset(1);
                        yych = *p;
                        if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                            current_block = 3479413196323096242;
                        } else if yych as ::core::ffi::c_int
                            <= 0xbf as ::core::ffi::c_int
                        {
                            current_block = 5661294714298103022;
                        } else {
                            current_block = 3479413196323096242;
                        }
                    }
                }
            }
            match current_block {
                3479413196323096242 => {}
                6921389324290243317 => {}
                _ => {
                    match current_block {
                        6084872583764826166 => {
                            yyaccept = 1 as ::core::ffi::c_uint;
                            p = p.offset(1);
                            m = p;
                            yych = *m;
                            if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                                current_block = 1496173058576481312;
                                break;
                            }
                            if !(yych as ::core::ffi::c_int
                                <= 0xbf as ::core::ffi::c_int)
                            {
                                current_block = 1496173058576481312;
                                break;
                            }
                        }
                        _ => {}
                    }
                    p = p.offset(1);
                    yych = *p;
                    if yych as ::core::ffi::c_int <= 0x7f as ::core::ffi::c_int {
                        current_block = 3479413196323096242;
                    } else if yych as ::core::ffi::c_int <= 0xbf as ::core::ffi::c_int {
                        current_block = 6921389324290243317;
                    } else {
                        current_block = 3479413196323096242;
                    }
                }
            }
        }
        match current_block {
            6921389324290243317 => {
                p = p.offset(1);
            }
            _ => {
                p = m;
                if !(yyaccept == 0 as ::core::ffi::c_uint) {
                    current_block = 1496173058576481312;
                    break;
                }
            }
        }
    }
    match current_block {
        8918230630317123762 => {
            p = p.offset(1);
            *error = b"current directory reference\0" as *const u8
                as *const ::core::ffi::c_char;
            return pcr_err_curr_dir;
        }
        15090052786889560393 => {
            p = p.offset(1);
            if **s as ::core::ffi::c_int == '/' as i32 {
                *s = (*s).offset(1);
                *len = (*len).wrapping_sub(1);
            }
            if (p.c_offset_from(*s as *const ::core::ffi::c_uchar) as ::core::ffi::c_long
                - 1 as ::core::ffi::c_long) as size_t != *len
            {
                *error = b"illegal character\0" as *const u8
                    as *const ::core::ffi::c_char;
                return pcr_err_illegal_char;
            }
            *error = ::core::ptr::null::<::core::ffi::c_char>();
            return pcr_is_ok;
        }
        8935013750965100290 => {
            p = p.offset(1);
            *error = b"upper directory reference\0" as *const u8
                as *const ::core::ffi::c_char;
            return pcr_err_up_dir;
        }
        1720365736856403255 => {
            p = p.offset(1);
        }
        _ => {}
    }
    *error = b"illegal character\0" as *const u8 as *const ::core::ffi::c_char;
    return pcr_err_illegal_char;
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
