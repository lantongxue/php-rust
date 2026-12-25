pub type pdo_scanner_t = _pdo_scanner_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _pdo_scanner_t {
    pub ptr: *const ::core::ffi::c_char,
    pub cur: *const ::core::ffi::c_char,
    pub tok: *const ::core::ffi::c_char,
    pub end: *const ::core::ffi::c_char,
}
#[no_mangle]
pub unsafe extern "C" fn pdo_mysql_scanner(mut s: *mut pdo_scanner_t) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut cursor: *const ::core::ffi::c_char = (*s).cur;
    (*s).tok = cursor;
    let mut yych: ::core::ffi::c_uchar = 0;
    let mut yyaccept: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    if ((*s).end.offset_from(cursor) as ::core::ffi::c_long) < 3 as ::core::ffi::c_long {
        if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
            (*s).cur = cursor;
            return 6 as ::core::ffi::c_int;
        }
    }
    yych = *cursor as ::core::ffi::c_uchar;
    match yych as ::core::ffi::c_int {
        0 => {
            current_block = 7113281703736369047;
        }
        34 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            cursor = cursor.offset(1);
            (*s).ptr = cursor;
            yych = *(*s).ptr as ::core::ffi::c_uchar;
            if yych as ::core::ffi::c_int >= 0x1 as ::core::ffi::c_int {
                loop {
                    match yych as ::core::ffi::c_int {
                        0 => {
                            current_block = 7113281703736369047;
                            break;
                        }
                        34 => {
                            yyaccept = 1 as ::core::ffi::c_uint;
                            cursor = cursor.offset(1);
                            (*s).ptr = cursor;
                            if (*s).end <= cursor {
                                if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                                    (*s).cur = cursor;
                                    return 6 as ::core::ffi::c_int;
                                }
                            }
                            yych = *cursor as ::core::ffi::c_uchar;
                            match yych as ::core::ffi::c_int {
                                34 => {}
                                _ => {
                                    current_block = 9298071427814958116;
                                    break;
                                }
                            }
                        }
                        92 => {
                            cursor = cursor.offset(1);
                            if (*s).end <= cursor {
                                if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                                    (*s).cur = cursor;
                                    return 6 as ::core::ffi::c_int;
                                }
                            }
                            yych = *cursor as ::core::ffi::c_uchar;
                            if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                                current_block = 7113281703736369047;
                                break;
                            }
                        }
                        _ => {}
                    }
                    cursor = cursor.offset(1);
                    if (*s).end <= cursor {
                        if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                            (*s).cur = cursor;
                            return 6 as ::core::ffi::c_int;
                        }
                    }
                    yych = *cursor as ::core::ffi::c_uchar;
                }
            } else {
                current_block = 2967194142463718516;
            }
        }
        35 => {
            cursor = cursor.offset(1);
            yych = *cursor as ::core::ffi::c_uchar;
            match yych as ::core::ffi::c_int {
                10 => {
                    current_block = 2967194142463718516;
                }
                _ => {
                    current_block = 18191726298260741291;
                }
            }
        }
        39 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            cursor = cursor.offset(1);
            (*s).ptr = cursor;
            yych = *(*s).ptr as ::core::ffi::c_uchar;
            if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                current_block = 2967194142463718516;
            } else {
                loop {
                    match yych as ::core::ffi::c_int {
                        0 => {
                            current_block = 7113281703736369047;
                            break;
                        }
                        39 => {
                            yyaccept = 2 as ::core::ffi::c_uint;
                            cursor = cursor.offset(1);
                            (*s).ptr = cursor;
                            if (*s).end <= cursor {
                                if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                                    (*s).cur = cursor;
                                    return 6 as ::core::ffi::c_int;
                                }
                            }
                            yych = *cursor as ::core::ffi::c_uchar;
                            match yych as ::core::ffi::c_int {
                                39 => {}
                                _ => {
                                    current_block = 13272357832221668295;
                                    break;
                                }
                            }
                        }
                        92 => {
                            cursor = cursor.offset(1);
                            if (*s).end <= cursor {
                                if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                                    (*s).cur = cursor;
                                    return 6 as ::core::ffi::c_int;
                                }
                            }
                            yych = *cursor as ::core::ffi::c_uchar;
                            if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                                current_block = 7113281703736369047;
                                break;
                            }
                        }
                        _ => {}
                    }
                    cursor = cursor.offset(1);
                    if (*s).end <= cursor {
                        if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                            (*s).cur = cursor;
                            return 6 as ::core::ffi::c_int;
                        }
                    }
                    yych = *cursor as ::core::ffi::c_uchar;
                }
            }
        }
        45 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            cursor = cursor.offset(1);
            (*s).ptr = cursor;
            yych = *(*s).ptr as ::core::ffi::c_uchar;
            match yych as ::core::ffi::c_int {
                45 => {
                    cursor = cursor.offset(1);
                    yych = *cursor as ::core::ffi::c_uchar;
                    match yych as ::core::ffi::c_int {
                        9 | 11 | 12 | 13 | 32 => {
                            current_block = 18191726298260741291;
                        }
                        _ => {
                            current_block = 7113281703736369047;
                        }
                    }
                }
                _ => {
                    current_block = 2967194142463718516;
                }
            }
        }
        47 => {
            cursor = cursor.offset(1);
            yych = *cursor as ::core::ffi::c_uchar;
            match yych as ::core::ffi::c_int {
                42 => {
                    '_yy27: loop {
                        cursor = cursor.offset(1);
                        if (*s).end <= cursor {
                            if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                                (*s).cur = cursor;
                                return 6 as ::core::ffi::c_int;
                            }
                        }
                        yych = *cursor as ::core::ffi::c_uchar;
                        match yych as ::core::ffi::c_int {
                            42 => {}
                            _ => {
                                continue;
                            }
                        }
                        loop {
                            cursor = cursor.offset(1);
                            if (*s).end <= cursor {
                                if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                                    (*s).cur = cursor;
                                    return 6 as ::core::ffi::c_int;
                                }
                            }
                            yych = *cursor as ::core::ffi::c_uchar;
                            match yych as ::core::ffi::c_int {
                                42 => {}
                                47 => {
                                    break '_yy27;
                                }
                                _ => {
                                    break;
                                }
                            }
                        }
                    }
                    cursor = cursor.offset(1);
                    current_block = 8212943240049861342;
                }
                _ => {
                    current_block = 2967194142463718516;
                }
            }
        }
        58 => {
            cursor = cursor.offset(1);
            yych = *cursor as ::core::ffi::c_uchar;
            match yych as ::core::ffi::c_int {
                48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 65 | 66 | 67 | 68 | 69 | 70
                | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 86
                | 87 | 88 | 89 | 90 | 95 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105
                | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113 | 114 | 115 | 116 | 117 | 118
                | 119 | 120 | 121 | 122 => {
                    current_block = 1025790856771171440;
                    loop {
                        match current_block {
                            1025790856771171440 => {
                                cursor = cursor.offset(1);
                                if (*s).end <= cursor {
                                    if (*s).end.offset(-(1 as ::core::ffi::c_int as isize))
                                        <= cursor
                                    {
                                        (*s).cur = cursor;
                                        return 6 as ::core::ffi::c_int;
                                    }
                                }
                                yych = *cursor as ::core::ffi::c_uchar;
                                match yych as ::core::ffi::c_int {
                                    48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 65 | 66
                                    | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78
                                    | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 86 | 87 | 88 | 89 | 90
                                    | 95 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105
                                    | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113 | 114 | 115
                                    | 116 | 117 | 118 | 119 | 120 | 121 | 122 => {
                                        current_block = 1025790856771171440;
                                        continue;
                                    }
                                    _ => {}
                                }
                                (*s).cur = cursor;
                                return 2 as ::core::ffi::c_int;
                            }
                            _ => {
                                cursor = cursor.offset(1);
                                if (*s).end <= cursor {
                                    if (*s).end.offset(-(1 as ::core::ffi::c_int as isize))
                                        <= cursor
                                    {
                                        (*s).cur = cursor;
                                        return 6 as ::core::ffi::c_int;
                                    }
                                }
                                yych = *cursor as ::core::ffi::c_uchar;
                                match yych as ::core::ffi::c_int {
                                    58 => {
                                        current_block = 13116351981471886338;
                                    }
                                    _ => {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    current_block = 9118646898883012367;
                }
                58 => {
                    current_block = 13116351981471886338;
                    loop {
                        match current_block {
                            1025790856771171440 => {
                                cursor = cursor.offset(1);
                                if (*s).end <= cursor {
                                    if (*s).end.offset(-(1 as ::core::ffi::c_int as isize))
                                        <= cursor
                                    {
                                        (*s).cur = cursor;
                                        return 6 as ::core::ffi::c_int;
                                    }
                                }
                                yych = *cursor as ::core::ffi::c_uchar;
                                match yych as ::core::ffi::c_int {
                                    48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 65 | 66
                                    | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78
                                    | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 86 | 87 | 88 | 89 | 90
                                    | 95 | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105
                                    | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113 | 114 | 115
                                    | 116 | 117 | 118 | 119 | 120 | 121 | 122 => {
                                        current_block = 1025790856771171440;
                                        continue;
                                    }
                                    _ => {}
                                }
                                (*s).cur = cursor;
                                return 2 as ::core::ffi::c_int;
                            }
                            _ => {
                                cursor = cursor.offset(1);
                                if (*s).end <= cursor {
                                    if (*s).end.offset(-(1 as ::core::ffi::c_int as isize))
                                        <= cursor
                                    {
                                        (*s).cur = cursor;
                                        return 6 as ::core::ffi::c_int;
                                    }
                                }
                                yych = *cursor as ::core::ffi::c_uchar;
                                match yych as ::core::ffi::c_int {
                                    58 => {
                                        current_block = 13116351981471886338;
                                    }
                                    _ => {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    current_block = 9118646898883012367;
                }
                _ => {
                    current_block = 2967194142463718516;
                }
            }
        }
        63 => {
            cursor = cursor.offset(1);
            yych = *cursor as ::core::ffi::c_uchar;
            match yych as ::core::ffi::c_int {
                63 => loop {
                    cursor = cursor.offset(1);
                    if (*s).end <= cursor {
                        if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                            (*s).cur = cursor;
                            return 6 as ::core::ffi::c_int;
                        }
                    }
                    yych = *cursor as ::core::ffi::c_uchar;
                    match yych as ::core::ffi::c_int {
                        63 => {}
                        _ => {
                            break;
                        }
                    }
                },
                _ => {
                    (*s).cur = cursor;
                    return 3 as ::core::ffi::c_int;
                }
            }
            current_block = 9118646898883012367;
        }
        96 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            cursor = cursor.offset(1);
            (*s).ptr = cursor;
            yych = *(*s).ptr as ::core::ffi::c_uchar;
            if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                current_block = 2967194142463718516;
            } else {
                loop {
                    match yych as ::core::ffi::c_int {
                        0 => {
                            current_block = 7113281703736369047;
                            break;
                        }
                        96 => {
                            yyaccept = 3 as ::core::ffi::c_uint;
                            cursor = cursor.offset(1);
                            (*s).ptr = cursor;
                            if (*s).end <= cursor {
                                if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                                    (*s).cur = cursor;
                                    return 6 as ::core::ffi::c_int;
                                }
                            }
                            yych = *cursor as ::core::ffi::c_uchar;
                            match yych as ::core::ffi::c_int {
                                96 => {}
                                _ => {
                                    current_block = 7842227085117848951;
                                    break;
                                }
                            }
                        }
                        _ => {}
                    }
                    cursor = cursor.offset(1);
                    if (*s).end <= cursor {
                        if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                            (*s).cur = cursor;
                            return 6 as ::core::ffi::c_int;
                        }
                    }
                    yych = *cursor as ::core::ffi::c_uchar;
                }
            }
        }
        _ => {
            loop {
                cursor = cursor.offset(1);
                if (*s).end <= cursor {
                    if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                        (*s).cur = cursor;
                        return 6 as ::core::ffi::c_int;
                    }
                }
                yych = *cursor as ::core::ffi::c_uchar;
                match yych as ::core::ffi::c_int {
                    0 | 34 | 35 | 39 | 45 | 47 | 58 | 63 | 96 => {
                        break;
                    }
                    _ => {}
                }
            }
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
    }
    match current_block {
        18191726298260741291 => {
            loop {
                cursor = cursor.offset(1);
                if (*s).end <= cursor {
                    if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor {
                        (*s).cur = cursor;
                        return 6 as ::core::ffi::c_int;
                    }
                }
                yych = *cursor as ::core::ffi::c_uchar;
                match yych as ::core::ffi::c_int {
                    10 => {
                        break;
                    }
                    _ => {}
                }
            }
            current_block = 8212943240049861342;
        }
        7113281703736369047 => {
            cursor = (*s).ptr;
            match yyaccept {
                0 => {
                    current_block = 2967194142463718516;
                }
                1 => {
                    current_block = 9298071427814958116;
                }
                2 => {
                    current_block = 13272357832221668295;
                }
                _ => {
                    current_block = 7842227085117848951;
                }
            }
        }
        9118646898883012367 => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
        _ => {}
    }
    match current_block {
        9298071427814958116 => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
        2967194142463718516 => {
            (*s).cur = (*s).tok.offset(1 as ::core::ffi::c_int as isize);
            return 1 as ::core::ffi::c_int;
        }
        8212943240049861342 => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
        13272357832221668295 => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
        _ => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
    };
}
