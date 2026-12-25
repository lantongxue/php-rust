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
pub unsafe extern "C" fn pdo_sqlite_scanner(mut s: *mut pdo_scanner_t) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let mut cursor: *const ::core::ffi::c_char = (*s).cur;
    (*s).tok = cursor;
    let mut yych: ::core::ffi::c_uchar = 0;
    let mut yyaccept: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    if ((*s).end.offset_from(cursor) as ::core::ffi::c_long) < 2 as ::core::ffi::c_long {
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
                '_yy15: loop {
                    match yych as ::core::ffi::c_int {
                        0 => {
                            current_block = 7113281703736369047;
                            break;
                        }
                        34 => {
                            current_block = 12768692016767509175;
                        }
                        _ => {
                            current_block = 12401127804299809024;
                        }
                    }
                    loop {
                        match current_block {
                            12401127804299809024 => {
                                cursor = cursor.offset(1);
                                break;
                            }
                            _ => {
                                yyaccept = 1 as ::core::ffi::c_uint;
                                cursor = cursor.offset(1);
                                (*s).ptr = cursor;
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
                                    0 => {
                                        current_block = 4490367070377647782;
                                        break '_yy15;
                                    }
                                    34 => {
                                        current_block = 12768692016767509175;
                                    }
                                    _ => {
                                        current_block = 12401127804299809024;
                                    }
                                }
                            }
                        }
                    }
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
        39 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            cursor = cursor.offset(1);
            (*s).ptr = cursor;
            yych = *(*s).ptr as ::core::ffi::c_uchar;
            if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                current_block = 2967194142463718516;
            } else {
                '_yy19: loop {
                    match yych as ::core::ffi::c_int {
                        0 => {
                            current_block = 7113281703736369047;
                            break;
                        }
                        39 => {
                            current_block = 15009058732249501334;
                        }
                        _ => {
                            current_block = 14691662503731156037;
                        }
                    }
                    loop {
                        match current_block {
                            14691662503731156037 => {
                                cursor = cursor.offset(1);
                                break;
                            }
                            _ => {
                                yyaccept = 2 as ::core::ffi::c_uint;
                                cursor = cursor.offset(1);
                                (*s).ptr = cursor;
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
                                    0 => {
                                        current_block = 16716275842472594668;
                                        break '_yy19;
                                    }
                                    39 => {
                                        current_block = 15009058732249501334;
                                    }
                                    _ => {
                                        current_block = 14691662503731156037;
                                    }
                                }
                            }
                        }
                    }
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
            cursor = cursor.offset(1);
            yych = *cursor as ::core::ffi::c_uchar;
            match yych as ::core::ffi::c_int {
                45 => {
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
                    current_block = 5951423074514345218;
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
                    '_yy24: loop {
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
                                    break '_yy24;
                                }
                                _ => {
                                    break;
                                }
                            }
                        }
                    }
                    cursor = cursor.offset(1);
                    current_block = 5951423074514345218;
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
                    current_block = 14001824166441162331;
                    loop {
                        match current_block {
                            14001824166441162331 => {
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
                                        current_block = 14001824166441162331;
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
                                        current_block = 12767509962132692144;
                                    }
                                    _ => {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    current_block = 5740878589544399727;
                }
                58 => {
                    current_block = 12767509962132692144;
                    loop {
                        match current_block {
                            14001824166441162331 => {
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
                                        current_block = 14001824166441162331;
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
                                        current_block = 12767509962132692144;
                                    }
                                    _ => {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    current_block = 5740878589544399727;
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
            current_block = 5740878589544399727;
        }
        91 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            cursor = cursor.offset(1);
            (*s).ptr = cursor;
            yych = *(*s).ptr as ::core::ffi::c_uchar;
            if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                current_block = 2967194142463718516;
            } else {
                '_yy31: loop {
                    match yych as ::core::ffi::c_int {
                        0 => {
                            current_block = 7113281703736369047;
                            break;
                        }
                        93 => {
                            current_block = 4464622419140974666;
                        }
                        _ => {
                            current_block = 13968849189324832325;
                        }
                    }
                    loop {
                        match current_block {
                            13968849189324832325 => {
                                cursor = cursor.offset(1);
                                break;
                            }
                            _ => {
                                yyaccept = 3 as ::core::ffi::c_uint;
                                cursor = cursor.offset(1);
                                (*s).ptr = cursor;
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
                                    0 => {
                                        current_block = 4444953895412709531;
                                        break '_yy31;
                                    }
                                    93 => {
                                        current_block = 4464622419140974666;
                                    }
                                    _ => {
                                        current_block = 13968849189324832325;
                                    }
                                }
                            }
                        }
                    }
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
        96 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            cursor = cursor.offset(1);
            (*s).ptr = cursor;
            yych = *(*s).ptr as ::core::ffi::c_uchar;
            if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                current_block = 2967194142463718516;
            } else {
                '_yy35: loop {
                    match yych as ::core::ffi::c_int {
                        0 => {
                            current_block = 7113281703736369047;
                            break;
                        }
                        96 => {
                            current_block = 11517119620867951752;
                        }
                        _ => {
                            current_block = 11897343466243098447;
                        }
                    }
                    loop {
                        match current_block {
                            11897343466243098447 => {
                                cursor = cursor.offset(1);
                                break;
                            }
                            _ => {
                                yyaccept = 4 as ::core::ffi::c_uint;
                                cursor = cursor.offset(1);
                                (*s).ptr = cursor;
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
                                    0 => {
                                        current_block = 9546502678113641003;
                                        break '_yy35;
                                    }
                                    96 => {
                                        current_block = 11517119620867951752;
                                    }
                                    _ => {
                                        current_block = 11897343466243098447;
                                    }
                                }
                            }
                        }
                    }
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
                    0 | 34 | 39 | 45 | 47 | 58 | 63 | 91 | 96 => {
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
        7113281703736369047 => {
            cursor = (*s).ptr;
            match yyaccept {
                0 => {
                    current_block = 2967194142463718516;
                }
                1 => {
                    current_block = 4490367070377647782;
                }
                2 => {
                    current_block = 16716275842472594668;
                }
                3 => {
                    current_block = 4444953895412709531;
                }
                _ => {
                    current_block = 9546502678113641003;
                }
            }
        }
        5740878589544399727 => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
        5951423074514345218 => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
        _ => {}
    }
    match current_block {
        4490367070377647782 => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
        2967194142463718516 => {
            (*s).cur = (*s).tok.offset(1 as ::core::ffi::c_int as isize);
            return 1 as ::core::ffi::c_int;
        }
        4444953895412709531 => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
        16716275842472594668 => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
        _ => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
    };
}
