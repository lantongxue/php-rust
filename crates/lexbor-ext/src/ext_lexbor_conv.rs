extern "C" {
    fn lexbor_dtoa(
        value: ::core::ffi::c_double,
        begin: *mut lxb_char_t,
        len: size_t,
    ) -> size_t;
    fn lexbor_strtod_internal(
        start: *const lxb_char_t,
        length: size_t,
        exp: ::core::ffi::c_int,
    ) -> ::core::ffi::c_double;
}
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type size_t = usize;
pub type int64_t = __int64_t;
pub type uint32_t = __uint32_t;
pub type lxb_char_t = ::core::ffi::c_uchar;
#[no_mangle]
pub unsafe extern "C" fn lexbor_conv_float_to_data(
    mut num: ::core::ffi::c_double,
    mut buf: *mut lxb_char_t,
    mut len: size_t,
) -> size_t {
    return lexbor_dtoa(num, buf, len);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_conv_long_to_data(
    mut num: ::core::ffi::c_long,
    mut buf: *mut lxb_char_t,
    mut len: size_t,
) -> size_t {
    return lexbor_conv_int64_to_data(num as int64_t, buf, len);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_conv_int64_to_data(
    mut num: int64_t,
    mut buf: *mut lxb_char_t,
    mut len: size_t,
) -> size_t {
    let mut tmp: int64_t = 0;
    let mut have_minus: size_t = 0;
    let mut i: size_t = 0;
    let mut length: size_t = 0;
    static mut digits: *const lxb_char_t = b"0123456789\0" as *const u8
        as *const ::core::ffi::c_char as *const lxb_char_t;
    if php_zend_type_core::value_is_nonzero(num) {
        tmp = num;
        length = 0 as size_t;
        have_minus = 0 as size_t;
        if php_zend_type_core::value_is_negative(num) {
            length = 1 as size_t;
            num = -num;
            have_minus = 1 as size_t;
        }
        while php_zend_type_core::value_is_nonzero(tmp) {
            length = length.wrapping_add(1 as size_t);
            tmp /= 10 as int64_t;
        }
    } else {
        if php_zend_type_core::value_is_positive(len) {
            *buf.offset(0 as ::core::ffi::c_int as isize) = '0' as i32 as lxb_char_t;
            return 1 as size_t;
        }
        return 0 as size_t;
    }
    if len < length {
        i = length.wrapping_add(have_minus).wrapping_sub(len);
        while i != have_minus {
            i = i.wrapping_sub(1 as size_t);
            num /= 10 as int64_t;
        }
        length = len;
    }
    if php_zend_type_core::value_is_nonzero(have_minus) {
        *buf.offset(0 as ::core::ffi::c_int as isize) = '-' as i32 as lxb_char_t;
    }
    i = length;
    *buf.offset(length as isize) = '\0' as i32 as lxb_char_t;
    while i != have_minus {
        i = i.wrapping_sub(1 as size_t);
        *buf.offset(i as isize) = *digits.offset((num % 10 as int64_t) as isize);
        num /= 10 as int64_t;
    }
    return length;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_conv_data_to_double(
    mut start: *mut *const lxb_char_t,
    mut len: size_t,
) -> ::core::ffi::c_double {
    let mut exponent: ::core::ffi::c_int = 0;
    let mut exp: ::core::ffi::c_int = 0;
    let mut insignf: ::core::ffi::c_int = 0;
    let mut c: lxb_char_t = 0;
    let mut pos: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut minus: bool = false;
    let mut ex_minus: bool = false;
    let mut num: ::core::ffi::c_double = 0.;
    let mut e: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut last: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut data: [lxb_char_t; 128] = [0; 128];
    end = (*start).offset(len as isize);
    exponent = 0 as ::core::ffi::c_int;
    insignf = 0 as ::core::ffi::c_int;
    pos = &raw mut data as *mut lxb_char_t;
    last = (&raw mut data as *mut lxb_char_t)
        .offset(::core::mem::size_of::<[lxb_char_t; 128]>() as usize as isize);
    minus = false_0 != 0;
    let mut current_block_7: u64;
    match **start as ::core::ffi::c_int {
        45 => {
            minus = true_0 != 0;
            current_block_7 = 11325753103643347762;
        }
        43 => {
            current_block_7 = 11325753103643347762;
        }
        _ => {
            current_block_7 = 3276175668257526147;
        }
    }
    match current_block_7 {
        11325753103643347762 => {
            *start = (*start).offset(1);
        }
        _ => {}
    }
    p = *start;
    while p < end {
        c = (*p as ::core::ffi::c_int - '0' as i32) as lxb_char_t;
        if c as ::core::ffi::c_int > 9 as ::core::ffi::c_int {
            break;
        }
        if pos < last as *mut lxb_char_t {
            let fresh0 = pos;
            pos = pos.offset(1);
            *fresh0 = *p;
        } else {
            insignf += 1;
        }
        p = p.offset(1);
    }
    if p < end && *p as ::core::ffi::c_int == '.' as i32 {
        p = p.offset(1);
        while p < end {
            c = (*p as ::core::ffi::c_int - '0' as i32) as lxb_char_t;
            if c as ::core::ffi::c_int > 9 as ::core::ffi::c_int {
                break;
            }
            if pos < last as *mut lxb_char_t {
                let fresh1 = pos;
                pos = pos.offset(1);
                *fresh1 = *p;
                exponent -= 1;
            }
            p = p.offset(1);
        }
    }
    e = p.offset(1 as ::core::ffi::c_int as isize);
    if e < end
        && (*p as ::core::ffi::c_int == 'e' as i32
            || *p as ::core::ffi::c_int == 'E' as i32)
    {
        ex_minus = false;
        if e.offset(1 as ::core::ffi::c_int as isize) < end {
            if *e as ::core::ffi::c_int == '-' as i32 {
                e = e.offset(1);
                ex_minus = true;
            } else if *e as ::core::ffi::c_int == '+' as i32 {
                e = e.offset(1);
            }
        }
        c = (*e as ::core::ffi::c_int - '0' as i32) as lxb_char_t;
        if c as ::core::ffi::c_int <= 9 as ::core::ffi::c_int {
            exp = c as ::core::ffi::c_int;
            p = e.offset(1 as ::core::ffi::c_int as isize);
            while p < end {
                c = (*p as ::core::ffi::c_int - '0' as i32) as lxb_char_t;
                if c as ::core::ffi::c_int > 9 as ::core::ffi::c_int {
                    break;
                }
                exp = exp * 10 as ::core::ffi::c_int + c as ::core::ffi::c_int;
                p = p.offset(1);
            }
            exponent += if php_zend_type_core::value_is_nonzero(ex_minus as ::core::ffi::c_int) { -exp } else { exp };
        }
    }
    *start = p;
    exponent += insignf;
    num = lexbor_strtod_internal(
        &raw mut data as *mut lxb_char_t,
        pos.offset_from(&raw mut data as *mut lxb_char_t) as ::core::ffi::c_long
            as size_t,
        exponent,
    );
    if minus {
        num = -num;
    }
    return num;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_conv_data_to_ulong(
    mut data: *mut *const lxb_char_t,
    mut length: size_t,
) -> ::core::ffi::c_ulong {
    let mut p: *const lxb_char_t = *data;
    let mut end: *const lxb_char_t = p.offset(length as isize);
    let mut last_number: ::core::ffi::c_ulong = 0 as ::core::ffi::c_ulong;
    let mut number: ::core::ffi::c_ulong = 0 as ::core::ffi::c_ulong;
    while p < end {
        if (*p as ::core::ffi::c_int) < '0' as i32
            || *p as ::core::ffi::c_int > '9' as i32
        {
            break;
        }
        number = ((*p as ::core::ffi::c_int - '0' as i32) as ::core::ffi::c_ulong)
            .wrapping_add(number.wrapping_mul(10 as ::core::ffi::c_ulong));
        if last_number > number {
            *data = p.offset(-(1 as ::core::ffi::c_int as isize));
            return last_number;
        }
        last_number = number;
        p = p.offset(1);
    }
    *data = p;
    return number;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_conv_data_to_long(
    mut data: *mut *const lxb_char_t,
    mut length: size_t,
) -> ::core::ffi::c_long {
    let mut minus: bool = false;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut end: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut n: ::core::ffi::c_ulong = 0 as ::core::ffi::c_ulong;
    let mut number: ::core::ffi::c_ulong = 0 as ::core::ffi::c_ulong;
    minus = false_0 != 0;
    p = *data;
    end = p.offset(length as isize);
    let mut current_block_4: u64;
    match *p as ::core::ffi::c_int {
        45 => {
            minus = true_0 != 0;
            current_block_4 = 14078082097893227206;
        }
        43 => {
            current_block_4 = 14078082097893227206;
        }
        _ => {
            current_block_4 = 2473556513754201174;
        }
    }
    match current_block_4 {
        14078082097893227206 => {
            p = p.offset(1);
        }
        _ => {}
    }
    while p < end {
        if (*p as ::core::ffi::c_int) < '0' as i32
            || *p as ::core::ffi::c_int > '9' as i32
        {
            break;
        }
        n = ((*p as ::core::ffi::c_int - '0' as i32) as ::core::ffi::c_ulong)
            .wrapping_add(number.wrapping_mul(10 as ::core::ffi::c_ulong));
        if n > LONG_MAX as ::core::ffi::c_ulong {
            p = p.offset(-(1 as ::core::ffi::c_int as isize));
            break;
        } else {
            number = n;
            p = p.offset(1);
        }
    }
    *data = p;
    return (if php_zend_type_core::value_is_nonzero(minus as ::core::ffi::c_int) {
        number.wrapping_neg()
    } else {
        number
    }) as ::core::ffi::c_long;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_conv_data_to_uint(
    mut data: *mut *const lxb_char_t,
    mut length: size_t,
) -> ::core::ffi::c_uint {
    let mut p: *const lxb_char_t = *data;
    let mut end: *const lxb_char_t = p.offset(length as isize);
    let mut last_number: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut number: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while p < end {
        if (*p as ::core::ffi::c_int) < '0' as i32
            || *p as ::core::ffi::c_int > '9' as i32
        {
            break;
        }
        number = ((*p as ::core::ffi::c_int - '0' as i32) as ::core::ffi::c_uint)
            .wrapping_add(number.wrapping_mul(10 as ::core::ffi::c_uint));
        if last_number > number {
            *data = p.offset(-(1 as ::core::ffi::c_int as isize));
            return last_number;
        }
        last_number = number;
        p = p.offset(1);
    }
    *data = p;
    return number;
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_conv_dec_to_hex(
    mut number: uint32_t,
    mut out: *mut lxb_char_t,
    mut length: size_t,
    mut upper: bool,
) -> size_t {
    let mut c: lxb_char_t = 0;
    let mut len: size_t = 0;
    let mut tmp: uint32_t = 0;
    let mut map_str: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    static mut map_str_l: [lxb_char_t; 17] = { const __S: &[u8; 17] = b"0123456789abcdef\0"; let mut __a = [0 as lxb_char_t; 17]; let mut __i = 0usize; while __i < 17 { __a[__i] = __S[__i] as lxb_char_t; __i += 1; } __a };
    static mut map_str_u: [lxb_char_t; 17] = { const __S: &[u8; 17] = b"0123456789ABCDEF\0"; let mut __a = [0 as lxb_char_t; 17]; let mut __i = 0usize; while __i < 17 { __a[__i] = __S[__i] as lxb_char_t; __i += 1; } __a };
    map_str = if php_zend_type_core::value_is_nonzero(upper as ::core::ffi::c_int) {
        &raw const map_str_u as *const lxb_char_t
    } else {
        &raw const map_str_l as *const lxb_char_t
    };
    if php_zend_type_core::value_is_nonzero(number) {
        tmp = number;
        len = 0 as size_t;
        while php_zend_type_core::value_is_nonzero(tmp) {
            len = len.wrapping_add(1 as size_t);
            tmp = tmp.wrapping_div(16 as uint32_t);
        }
    } else {
        if php_zend_type_core::value_is_positive(length) {
            *out.offset(0 as ::core::ffi::c_int as isize) = '0' as i32 as lxb_char_t;
            return 1 as size_t;
        }
        return 0 as size_t;
    }
    length = len.wrapping_sub(1 as size_t);
    while php_zend_type_core::value_is_nonzero(number) {
        c = number.wrapping_rem(16 as uint32_t) as lxb_char_t;
        number = number.wrapping_div(16 as uint32_t);
        let fresh2 = length;
        length = length.wrapping_sub(1);
        *out.offset(fresh2 as isize) = *map_str.offset(c as isize);
    }
    return len;
}
pub const LONG_MAX: ::core::ffi::c_long = __LONG_MAX__;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const __LONG_MAX__: ::core::ffi::c_long = ::core::ffi::c_long::MAX;
