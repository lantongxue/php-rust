extern "C" {
    fn lexbor_cached_power_dec(
        exp: ::core::ffi::c_int,
        dec_exp: *mut ::core::ffi::c_int,
    ) -> lexbor_diyfp_t;
}
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
pub type uint64_t = __uint64_t;
pub type size_t = usize;
pub type lxb_char_t = ::core::ffi::c_uchar;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lexbor_diyfp_t {
    pub significand: uint64_t,
    pub exp: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub d: ::core::ffi::c_double,
    pub u64_0: uint64_t,
}
pub const UINT64_MAX: uint64_t = uint64_t::MAX;
pub const LEXBOR_DBL_SIGNIFICAND_SIZE: ::core::ffi::c_int = 52 as ::core::ffi::c_int;
pub const LEXBOR_DBL_EXPONENT_BIAS: ::core::ffi::c_int = 0x3ff as ::core::ffi::c_int
    + LEXBOR_DBL_SIGNIFICAND_SIZE;
pub const LEXBOR_DBL_EXPONENT_MAX: ::core::ffi::c_int = 0x7ff as ::core::ffi::c_int
    - LEXBOR_DBL_EXPONENT_BIAS;
pub const LEXBOR_DBL_EXPONENT_DENORMAL: ::core::ffi::c_int = -LEXBOR_DBL_EXPONENT_BIAS
    + 1 as ::core::ffi::c_int;
pub const LEXBOR_DBL_SIGNIFICAND_MASK: uint64_t = ((0xfffff as ::core::ffi::c_int
    as uint64_t) << 32 as ::core::ffi::c_int)
    .wrapping_add(0xffffffff as uint64_t);
pub const LEXBOR_DBL_HIDDEN_BIT: uint64_t = ((0x100000 as ::core::ffi::c_int as uint64_t)
    << 32 as ::core::ffi::c_int)
    .wrapping_add(0 as uint64_t);
pub const LEXBOR_DIYFP_SIGNIFICAND_SIZE: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const LEXBOR_SIGNIFICAND_SIZE: ::core::ffi::c_int = 53 as ::core::ffi::c_int;
pub const LEXBOR_DECIMAL_EXPONENT_MIN: ::core::ffi::c_int = -(348 as ::core::ffi::c_int);
#[inline]
unsafe extern "C" fn lexbor_diyfp_leading_zeros64(mut x: uint64_t) -> uint64_t {
    let mut n: uint64_t = 0;
    if php_zend_type_core::value_is_zero(x) {
        return 64 as uint64_t;
    }
    n = 0 as uint64_t;
    while x & 0x8000000000000000 as uint64_t == 0 as uint64_t {
        n = n.wrapping_add(1);
        x <<= 1 as ::core::ffi::c_int;
    }
    return n;
}
#[inline]
unsafe extern "C" fn lexbor_diyfp_2d(mut v: lexbor_diyfp_t) -> ::core::ffi::c_double {
    let mut exp: ::core::ffi::c_int = 0;
    let mut significand: uint64_t = 0;
    let mut biased_exp: uint64_t = 0;
    let mut u: C2RustUnnamed = C2RustUnnamed { d: 0. };
    exp = v.exp;
    significand = v.significand;
    while significand > LEXBOR_DBL_HIDDEN_BIT.wrapping_add(LEXBOR_DBL_SIGNIFICAND_MASK) {
        significand >>= 1 as ::core::ffi::c_int;
        exp += 1;
    }
    if exp >= LEXBOR_DBL_EXPONENT_MAX {
        return ::core::f32::INFINITY as ::core::ffi::c_double;
    }
    if exp < LEXBOR_DBL_EXPONENT_DENORMAL {
        return 0.0f64;
    }
    while exp > LEXBOR_DBL_EXPONENT_DENORMAL
        && php_zend_type_core::flags_are_clear(significand, LEXBOR_DBL_HIDDEN_BIT)
    {
        significand <<= 1 as ::core::ffi::c_int;
        exp -= 1;
    }
    if exp == LEXBOR_DBL_EXPONENT_DENORMAL
        && php_zend_type_core::flags_are_clear(significand, LEXBOR_DBL_HIDDEN_BIT)
    {
        biased_exp = 0 as uint64_t;
    } else {
        biased_exp = (exp + LEXBOR_DBL_EXPONENT_BIAS) as uint64_t;
    }
    u.u64_0 = significand & LEXBOR_DBL_SIGNIFICAND_MASK
        | biased_exp << LEXBOR_DBL_SIGNIFICAND_SIZE;
    return u.d;
}
#[inline]
unsafe extern "C" fn lexbor_diyfp_shift_left(
    mut v: lexbor_diyfp_t,
    mut shift: ::core::ffi::c_uint,
) -> lexbor_diyfp_t {
    return lexbor_diyfp_t {
        significand: v.significand << shift,
        exp: (v.exp as ::core::ffi::c_uint).wrapping_sub(shift) as ::core::ffi::c_int,
    };
}
#[inline]
unsafe extern "C" fn lexbor_diyfp_shift_right(
    mut v: lexbor_diyfp_t,
    mut shift: ::core::ffi::c_uint,
) -> lexbor_diyfp_t {
    return lexbor_diyfp_t {
        significand: v.significand >> shift,
        exp: (v.exp as ::core::ffi::c_uint).wrapping_add(shift) as ::core::ffi::c_int,
    };
}
#[inline]
unsafe extern "C" fn lexbor_diyfp_mul(
    mut lhs: lexbor_diyfp_t,
    mut rhs: lexbor_diyfp_t,
) -> lexbor_diyfp_t {
    let mut a: uint64_t = 0;
    let mut b: uint64_t = 0;
    let mut c: uint64_t = 0;
    let mut d: uint64_t = 0;
    let mut ac: uint64_t = 0;
    let mut bc: uint64_t = 0;
    let mut ad: uint64_t = 0;
    let mut bd: uint64_t = 0;
    let mut tmp: uint64_t = 0;
    a = lhs.significand >> 32 as ::core::ffi::c_int;
    b = lhs.significand & 0xffffffff as uint64_t;
    c = rhs.significand >> 32 as ::core::ffi::c_int;
    d = rhs.significand & 0xffffffff as uint64_t;
    ac = a.wrapping_mul(c);
    bc = b.wrapping_mul(c);
    ad = a.wrapping_mul(d);
    bd = b.wrapping_mul(d);
    tmp = (bd >> 32 as ::core::ffi::c_int)
        .wrapping_add(ad & 0xffffffff as uint64_t)
        .wrapping_add(bc & 0xffffffff as uint64_t);
    tmp = tmp
        .wrapping_add(
            ((1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int) as uint64_t,
        );
    return lexbor_diyfp_t {
        significand: ac
            .wrapping_add(ad >> 32 as ::core::ffi::c_int)
            .wrapping_add(bc >> 32 as ::core::ffi::c_int)
            .wrapping_add(tmp >> 32 as ::core::ffi::c_int),
        exp: lhs.exp + rhs.exp + 64 as ::core::ffi::c_int,
    };
}
#[inline]
unsafe extern "C" fn lexbor_diyfp_normalize(mut v: lexbor_diyfp_t) -> lexbor_diyfp_t {
    return lexbor_diyfp_shift_left(
        v,
        lexbor_diyfp_leading_zeros64(v.significand) as ::core::ffi::c_uint,
    );
}
pub const LEXBOR_DECIMAL_POWER_MAX: ::core::ffi::c_int = 309 as ::core::ffi::c_int;
pub const LEXBOR_DECIMAL_POWER_MIN: ::core::ffi::c_int = -(324 as ::core::ffi::c_int);
pub const LEXBOR_UINT64_DECIMAL_DIGITS_MAX: ::core::ffi::c_int = 19
    as ::core::ffi::c_int;
pub const LEXBOR_DENOM_LOG: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const LEXBOR_DENOM: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << LEXBOR_DENOM_LOG;
#[inline]
unsafe extern "C" fn lexbor_strtod_read_uint64(
    mut start: *const lxb_char_t,
    mut length: size_t,
    mut ndigits: *mut size_t,
) -> uint64_t {
    let mut d: lxb_char_t = 0;
    let mut value: uint64_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut e: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    value = 0 as uint64_t;
    p = start;
    e = p.offset(length as isize);
    while p < e
        && value
            <= UINT64_MAX
                .wrapping_div(10 as uint64_t)
                .wrapping_sub(1 as uint64_t)
    {
        let fresh0 = p;
        p = p.offset(1);
        d = (*fresh0 as ::core::ffi::c_int - '0' as i32) as lxb_char_t;
        value = (10 as uint64_t).wrapping_mul(value).wrapping_add(d as uint64_t);
    }
    *ndigits = p.offset_from(start) as ::core::ffi::c_long as size_t;
    return value;
}
unsafe extern "C" fn lexbor_strtod_diyfp_read(
    mut start: *const lxb_char_t,
    mut length: size_t,
    mut remaining: *mut ::core::ffi::c_int,
) -> lexbor_diyfp_t {
    let mut read: size_t = 0;
    let mut significand: uint64_t = 0;
    significand = lexbor_strtod_read_uint64(start, length, &raw mut read);
    if length != read {
        if *start.offset(read as isize) as ::core::ffi::c_int >= '5' as i32 {
            significand = significand.wrapping_add(1);
        }
    }
    *remaining = length.wrapping_sub(read) as ::core::ffi::c_int;
    return lexbor_diyfp_t {
        significand: significand,
        exp: 0 as ::core::ffi::c_int,
    };
}
#[inline]
unsafe extern "C" fn lexbor_strtod_adjust_pow10(
    mut exp: ::core::ffi::c_int,
) -> lexbor_diyfp_t {
    match exp {
        1 => {
            return lexbor_diyfp_t {
                significand: ((0xa0000000 as ::core::ffi::c_uint as uint64_t)
                    << 32 as ::core::ffi::c_int)
                    .wrapping_add(0 as uint64_t),
                exp: -(60 as ::core::ffi::c_int),
            };
        }
        2 => {
            return lexbor_diyfp_t {
                significand: ((0xc8000000 as ::core::ffi::c_uint as uint64_t)
                    << 32 as ::core::ffi::c_int)
                    .wrapping_add(0 as uint64_t),
                exp: -(57 as ::core::ffi::c_int),
            };
        }
        3 => {
            return lexbor_diyfp_t {
                significand: ((0xfa000000 as ::core::ffi::c_uint as uint64_t)
                    << 32 as ::core::ffi::c_int)
                    .wrapping_add(0 as uint64_t),
                exp: -(54 as ::core::ffi::c_int),
            };
        }
        4 => {
            return lexbor_diyfp_t {
                significand: ((0x9c400000 as ::core::ffi::c_uint as uint64_t)
                    << 32 as ::core::ffi::c_int)
                    .wrapping_add(0 as uint64_t),
                exp: -(50 as ::core::ffi::c_int),
            };
        }
        5 => {
            return lexbor_diyfp_t {
                significand: ((0xc3500000 as ::core::ffi::c_uint as uint64_t)
                    << 32 as ::core::ffi::c_int)
                    .wrapping_add(0 as uint64_t),
                exp: -(47 as ::core::ffi::c_int),
            };
        }
        6 => {
            return lexbor_diyfp_t {
                significand: ((0xf4240000 as ::core::ffi::c_uint as uint64_t)
                    << 32 as ::core::ffi::c_int)
                    .wrapping_add(0 as uint64_t),
                exp: -(44 as ::core::ffi::c_int),
            };
        }
        7 => {
            return lexbor_diyfp_t {
                significand: ((0x98968000 as ::core::ffi::c_uint as uint64_t)
                    << 32 as ::core::ffi::c_int)
                    .wrapping_add(0 as uint64_t),
                exp: -(40 as ::core::ffi::c_int),
            };
        }
        _ => {
            return lexbor_diyfp_t {
                significand: 0 as uint64_t,
                exp: 0 as ::core::ffi::c_int,
            };
        }
    };
}
#[inline]
unsafe extern "C" fn lexbor_strtod_diyfp_sgnd_size(
    mut order: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if order >= LEXBOR_DBL_EXPONENT_DENORMAL + LEXBOR_SIGNIFICAND_SIZE {
        return LEXBOR_SIGNIFICAND_SIZE;
    }
    if order <= LEXBOR_DBL_EXPONENT_DENORMAL {
        return 0 as ::core::ffi::c_int;
    }
    return order - LEXBOR_DBL_EXPONENT_DENORMAL;
}
unsafe extern "C" fn lexbor_strtod_diyfp_strtod(
    mut start: *const lxb_char_t,
    mut length: size_t,
    mut exp: ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    let mut magnitude: ::core::ffi::c_int = 0;
    let mut prec_digits: ::core::ffi::c_int = 0;
    let mut remaining: ::core::ffi::c_int = 0;
    let mut dec_exp: ::core::ffi::c_int = 0;
    let mut adj_exp: ::core::ffi::c_int = 0;
    let mut orig_e: ::core::ffi::c_int = 0;
    let mut shift: ::core::ffi::c_int = 0;
    let mut error: int64_t = 0;
    let mut prec_bits: uint64_t = 0;
    let mut half_way: uint64_t = 0;
    let mut value: lexbor_diyfp_t = lexbor_diyfp_t {
        significand: 0,
        exp: 0,
    };
    let mut pow: lexbor_diyfp_t = lexbor_diyfp_t {
        significand: 0,
        exp: 0,
    };
    let mut adj_pow: lexbor_diyfp_t = lexbor_diyfp_t {
        significand: 0,
        exp: 0,
    };
    let mut rounded: lexbor_diyfp_t = lexbor_diyfp_t {
        significand: 0,
        exp: 0,
    };
    value = lexbor_strtod_diyfp_read(start, length, &raw mut remaining);
    exp += remaining;
    error = (if remaining == 0 as ::core::ffi::c_int {
        0 as ::core::ffi::c_int
    } else {
        LEXBOR_DENOM / 2 as ::core::ffi::c_int
    }) as int64_t;
    orig_e = value.exp;
    value = lexbor_diyfp_normalize(value);
    error <<= orig_e - value.exp;
    if exp < LEXBOR_DECIMAL_EXPONENT_MIN {
        return 0.0f64;
    }
    pow = lexbor_cached_power_dec(exp, &raw mut dec_exp);
    if dec_exp != exp {
        adj_exp = exp - dec_exp;
        adj_pow = lexbor_strtod_adjust_pow10(exp - dec_exp);
        value = lexbor_diyfp_mul(value, adj_pow);
        if (LEXBOR_UINT64_DECIMAL_DIGITS_MAX - length as ::core::ffi::c_int) < adj_exp {
            error += (LEXBOR_DENOM / 2 as ::core::ffi::c_int) as int64_t;
        }
    }
    value = lexbor_diyfp_mul(value, pow);
    error
        += (LEXBOR_DENOM
            + (if php_zend_type_core::value_is_nonzero(error) {
                1 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            })) as int64_t;
    orig_e = value.exp;
    value = lexbor_diyfp_normalize(value);
    error <<= orig_e - value.exp;
    magnitude = LEXBOR_DIYFP_SIGNIFICAND_SIZE + value.exp;
    prec_digits = LEXBOR_DIYFP_SIGNIFICAND_SIZE
        - lexbor_strtod_diyfp_sgnd_size(magnitude);
    if prec_digits + LEXBOR_DENOM_LOG >= LEXBOR_DIYFP_SIGNIFICAND_SIZE {
        shift = prec_digits + LEXBOR_DENOM_LOG - LEXBOR_DIYFP_SIGNIFICAND_SIZE
            + 1 as ::core::ffi::c_int;
        value = lexbor_diyfp_shift_right(value, shift as ::core::ffi::c_uint);
        error = (error >> shift) + 1 as int64_t + LEXBOR_DENOM as int64_t;
        prec_digits -= shift;
    }
    prec_bits = value.significand
        & ((1 as ::core::ffi::c_int as uint64_t) << prec_digits)
            .wrapping_sub(1 as uint64_t);
    prec_bits = prec_bits.wrapping_mul(LEXBOR_DENOM as uint64_t);
    half_way = (1 as ::core::ffi::c_int as uint64_t)
        << prec_digits - 1 as ::core::ffi::c_int;
    half_way = half_way.wrapping_mul(LEXBOR_DENOM as uint64_t);
    rounded = lexbor_diyfp_shift_right(value, prec_digits as ::core::ffi::c_uint);
    if prec_bits >= half_way.wrapping_add(error as uint64_t) {
        rounded.significand = rounded.significand.wrapping_add(1);
    }
    return lexbor_diyfp_2d(rounded);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_strtod_internal(
    mut start: *const lxb_char_t,
    mut length: size_t,
    mut exp: ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    let mut left: size_t = 0;
    let mut right: size_t = 0;
    let mut p: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut e: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    let mut b: *const lxb_char_t = ::core::ptr::null::<lxb_char_t>();
    p = start;
    e = p.offset(length as isize);
    while p < e {
        if *p as ::core::ffi::c_int != '0' as i32 {
            start = p;
            break;
        } else {
            p = p.offset(1);
        }
    }
    left = e.offset_from(p) as ::core::ffi::c_long as size_t;
    b = start;
    p = b.offset(left as isize).offset(-(1 as ::core::ffi::c_int as isize));
    while p > b {
        if *p as ::core::ffi::c_int != '0' as i32 {
            break;
        }
        p = p.offset(-1);
    }
    right = (p.offset_from(b) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
        as size_t;
    length = right;
    if php_zend_type_core::value_is_zero(length) {
        return 0.0f64;
    }
    exp += left.wrapping_sub(right) as ::core::ffi::c_int;
    if exp + length as ::core::ffi::c_int - 1 as ::core::ffi::c_int
        >= LEXBOR_DECIMAL_POWER_MAX
    {
        return ::core::f32::INFINITY as ::core::ffi::c_double;
    }
    if exp + length as ::core::ffi::c_int <= LEXBOR_DECIMAL_POWER_MIN {
        return 0.0f64;
    }
    return lexbor_strtod_diyfp_strtod(start, length, exp);
}
