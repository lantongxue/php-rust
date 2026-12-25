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
pub unsafe extern "C" fn pdo_pgsql_scanner(
    mut s: *mut pdo_scanner_t,
) -> ::core::ffi::c_int {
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
            current_block = 11292135280016145212;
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
                            current_block = 11292135280016145212;
                            break;
                        }
                        34 => {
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
                                34 => {}
                                _ => {
                                    current_block = 5801580992959752757;
                                    break;
                                }
                            }
                        }
                        _ => {}
                    }
                    cursor = cursor.offset(1);
                    if (*s).end <= cursor {
                        if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor
                        {
                            (*s).cur = cursor;
                            return 6 as ::core::ffi::c_int;
                        }
                    }
                    yych = *cursor as ::core::ffi::c_uchar;
                }
            } else {
                current_block = 8052884711265326548;
            }
        }
        36 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            cursor = cursor.offset(1);
            (*s).ptr = cursor;
            yych = *(*s).ptr as ::core::ffi::c_uchar;
            match yych as ::core::ffi::c_int {
                0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16
                | 17 | 18 | 19 | 20 | 21 | 22 | 23 | 24 | 25 | 26 | 27 | 28 | 29 | 30
                | 31 | 32 | 33 | 34 | 35 | 37 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 45
                | 46 | 47 | 48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 58 | 59
                | 60 | 61 | 62 | 63 | 64 | 91 | 92 | 93 | 94 | 96 | 123 | 124 | 125 | 126
                | 127 => {
                    current_block = 8052884711265326548;
                }
                36 => {
                    current_block = 122425387405968531;
                    loop {
                        match current_block {
                            122425387405968531 => {
                                cursor = cursor.offset(1);
                                (*s).cur = cursor;
                                return 5 as ::core::ffi::c_int;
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
                                    0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13
                                    | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 | 24 | 25
                                    | 26 | 27 | 28 | 29 | 30 | 31 | 32 | 33 | 34 | 35 | 37 | 38
                                    | 39 | 40 | 41 | 42 | 43 | 44 | 45 | 46 | 47 | 58 | 59 | 60
                                    | 61 | 62 | 63 | 64 | 91 | 92 | 93 | 94 | 96 | 123 | 124
                                    | 125 | 126 | 127 => {
                                        break;
                                    }
                                    36 => {
                                        current_block = 122425387405968531;
                                    }
                                    _ => {
                                        current_block = 17632740487033050011;
                                    }
                                }
                            }
                        }
                    }
                    current_block = 11292135280016145212;
                }
                _ => {
                    current_block = 17632740487033050011;
                    loop {
                        match current_block {
                            122425387405968531 => {
                                cursor = cursor.offset(1);
                                (*s).cur = cursor;
                                return 5 as ::core::ffi::c_int;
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
                                    0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13
                                    | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 | 24 | 25
                                    | 26 | 27 | 28 | 29 | 30 | 31 | 32 | 33 | 34 | 35 | 37 | 38
                                    | 39 | 40 | 41 | 42 | 43 | 44 | 45 | 46 | 47 | 58 | 59 | 60
                                    | 61 | 62 | 63 | 64 | 91 | 92 | 93 | 94 | 96 | 123 | 124
                                    | 125 | 126 | 127 => {
                                        break;
                                    }
                                    36 => {
                                        current_block = 122425387405968531;
                                    }
                                    _ => {
                                        current_block = 17632740487033050011;
                                    }
                                }
                            }
                        }
                    }
                    current_block = 11292135280016145212;
                }
            }
        }
        39 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            cursor = cursor.offset(1);
            (*s).ptr = cursor;
            yych = *(*s).ptr as ::core::ffi::c_uchar;
            if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                current_block = 8052884711265326548;
            } else {
                loop {
                    match yych as ::core::ffi::c_int {
                        0 => {
                            current_block = 11292135280016145212;
                            break;
                        }
                        39 => {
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
                                39 => {}
                                _ => {
                                    current_block = 15262959491397422471;
                                    break;
                                }
                            }
                        }
                        _ => {}
                    }
                    cursor = cursor.offset(1);
                    if (*s).end <= cursor {
                        if (*s).end.offset(-(1 as ::core::ffi::c_int as isize)) <= cursor
                        {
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
                            if (*s).end.offset(-(1 as ::core::ffi::c_int as isize))
                                <= cursor
                            {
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
                    current_block = 1547377272902259566;
                }
                _ => {
                    current_block = 8052884711265326548;
                }
            }
        }
        47 => {
            cursor = cursor.offset(1);
            yych = *cursor as ::core::ffi::c_uchar;
            match yych as ::core::ffi::c_int {
                42 => {
                    '_yy26: loop {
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
                            42 => {}
                            _ => {
                                continue;
                            }
                        }
                        loop {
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
                                42 => {}
                                47 => {
                                    break '_yy26;
                                }
                                _ => {
                                    break;
                                }
                            }
                        }
                    }
                    cursor = cursor.offset(1);
                    current_block = 1547377272902259566;
                }
                _ => {
                    current_block = 8052884711265326548;
                }
            }
        }
        58 => {
            cursor = cursor.offset(1);
            yych = *cursor as ::core::ffi::c_uchar;
            match yych as ::core::ffi::c_int {
                48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 65 | 66 | 67 | 68 | 69
                | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83
                | 84 | 85 | 86 | 87 | 88 | 89 | 90 | 95 | 97 | 98 | 99 | 100 | 101 | 102
                | 103 | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113 | 114
                | 115 | 116 | 117 | 118 | 119 | 120 | 121 | 122 => {
                    current_block = 5493436868934023270;
                    loop {
                        match current_block {
                            5493436868934023270 => {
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
                                        current_block = 5493436868934023270;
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
                                        current_block = 8959436872824398371;
                                        continue;
                                    }
                                    _ => {}
                                }
                                (*s).cur = cursor;
                                return 1 as ::core::ffi::c_int;
                            }
                        }
                    }
                }
                58 => {
                    current_block = 8959436872824398371;
                    loop {
                        match current_block {
                            5493436868934023270 => {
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
                                        current_block = 5493436868934023270;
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
                                        current_block = 8959436872824398371;
                                        continue;
                                    }
                                    _ => {}
                                }
                                (*s).cur = cursor;
                                return 1 as ::core::ffi::c_int;
                            }
                        }
                    }
                }
                _ => {
                    current_block = 8052884711265326548;
                }
            }
        }
        63 => {
            cursor = cursor.offset(1);
            yych = *cursor as ::core::ffi::c_uchar;
            match yych as ::core::ffi::c_int {
                63 => {
                    cursor = cursor.offset(1);
                    (*s).cur = cursor;
                    return 4 as ::core::ffi::c_int;
                }
                _ => {
                    (*s).cur = cursor;
                    return 3 as ::core::ffi::c_int;
                }
            }
        }
        69 | 101 => {
            yyaccept = 0 as ::core::ffi::c_uint;
            cursor = cursor.offset(1);
            (*s).ptr = cursor;
            yych = *(*s).ptr as ::core::ffi::c_uchar;
            match yych as ::core::ffi::c_int {
                39 => {
                    loop {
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
                            0 => {
                                current_block = 11292135280016145212;
                                break;
                            }
                            39 => {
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
                                    39 => {}
                                    _ => {
                                        current_block = 4084818335102493759;
                                        break;
                                    }
                                }
                            }
                            92 => {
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
                                if php_zend_type_core::value_is_nonpositive(yych as ::core::ffi::c_int) {
                                    current_block = 11292135280016145212;
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                _ => {
                    current_block = 8052884711265326548;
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
                    0 | 34 | 36 | 39 | 45 | 47 | 58 | 63 | 69 | 101 => {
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
        11292135280016145212 => {
            cursor = (*s).ptr;
            match yyaccept {
                0 => {
                    current_block = 8052884711265326548;
                }
                1 => {
                    current_block = 5801580992959752757;
                }
                2 => {
                    current_block = 15262959491397422471;
                }
                _ => {
                    current_block = 4084818335102493759;
                }
            }
        }
        1547377272902259566 => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
        _ => {}
    }
    match current_block {
        5801580992959752757 => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
        8052884711265326548 => {
            (*s).cur = (*s).tok.offset(1 as ::core::ffi::c_int as isize);
            return 1 as ::core::ffi::c_int;
        }
        15262959491397422471 => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
        _ => {
            (*s).cur = cursor;
            return 1 as ::core::ffi::c_int;
        }
    };
}
