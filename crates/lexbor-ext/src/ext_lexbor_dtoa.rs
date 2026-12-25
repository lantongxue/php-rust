extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn lexbor_cached_power_bin(
        exp: ::core::ffi::c_int,
        dec_exp: *mut ::core::ffi::c_int,
    ) -> lexbor_diyfp_t;
}
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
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
pub const LEXBOR_DBL_SIGNIFICAND_SIZE: ::core::ffi::c_int = 52 as ::core::ffi::c_int;
pub const LEXBOR_DBL_EXPONENT_BIAS: ::core::ffi::c_int = 0x3ff as ::core::ffi::c_int
    + LEXBOR_DBL_SIGNIFICAND_SIZE;
pub const LEXBOR_DBL_EXPONENT_MIN: ::core::ffi::c_int = -LEXBOR_DBL_EXPONENT_BIAS;
pub const LEXBOR_DBL_SIGNIFICAND_MASK: uint64_t = ((0xfffff as ::core::ffi::c_int
    as uint64_t) << 32 as ::core::ffi::c_int)
    .wrapping_add(0xffffffff as uint64_t);
pub const LEXBOR_DBL_HIDDEN_BIT: uint64_t = ((0x100000 as ::core::ffi::c_int as uint64_t)
    << 32 as ::core::ffi::c_int)
    .wrapping_add(0 as uint64_t);
pub const LEXBOR_DBL_EXPONENT_MASK: uint64_t = ((0x7ff00000 as ::core::ffi::c_int
    as uint64_t) << 32 as ::core::ffi::c_int)
    .wrapping_add(0 as uint64_t);
pub const LEXBOR_DIYFP_SIGNIFICAND_SIZE: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
pub const LEXBOR_SIGNIFICAND_SHIFT: ::core::ffi::c_int = LEXBOR_DIYFP_SIGNIFICAND_SIZE
    - LEXBOR_DBL_SIGNIFICAND_SIZE;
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
unsafe extern "C" fn lexbor_diyfp_from_d2(
    mut d: ::core::ffi::c_double,
) -> lexbor_diyfp_t {
    let mut biased_exp: ::core::ffi::c_int = 0;
    let mut significand: uint64_t = 0;
    let mut r: lexbor_diyfp_t = lexbor_diyfp_t {
        significand: 0,
        exp: 0,
    };
    let mut u: C2RustUnnamed = C2RustUnnamed { d: 0. };
    u.d = d;
    biased_exp = ((u.u64_0 & LEXBOR_DBL_EXPONENT_MASK) >> LEXBOR_DBL_SIGNIFICAND_SIZE)
        as ::core::ffi::c_int;
    significand = u.u64_0 & LEXBOR_DBL_SIGNIFICAND_MASK;
    if biased_exp != 0 as ::core::ffi::c_int {
        r.significand = significand.wrapping_add(LEXBOR_DBL_HIDDEN_BIT);
        r.exp = biased_exp - LEXBOR_DBL_EXPONENT_BIAS;
    } else {
        r.significand = significand;
        r.exp = LEXBOR_DBL_EXPONENT_MIN + 1 as ::core::ffi::c_int;
    }
    return r;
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
unsafe extern "C" fn lexbor_diyfp_sub(
    mut lhs: lexbor_diyfp_t,
    mut rhs: lexbor_diyfp_t,
) -> lexbor_diyfp_t {
    return lexbor_diyfp_t {
        significand: lhs.significand.wrapping_sub(rhs.significand),
        exp: lhs.exp,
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
#[inline]
unsafe extern "C" fn lexbor_grisu2_round(
    mut start: *mut lxb_char_t,
    mut len: size_t,
    mut delta: uint64_t,
    mut rest: uint64_t,
    mut ten_kappa: uint64_t,
    mut wp_w: uint64_t,
) {
    while rest < wp_w && delta.wrapping_sub(rest) >= ten_kappa
        && (rest.wrapping_add(ten_kappa) < wp_w
            || wp_w.wrapping_sub(rest) > rest.wrapping_add(ten_kappa).wrapping_sub(wp_w))
    {
        let ref mut fresh1 = *start.offset(len.wrapping_sub(1 as size_t) as isize);
        *fresh1 = (*fresh1).wrapping_sub(1);
        rest = rest.wrapping_add(ten_kappa);
    }
}
#[inline]
unsafe extern "C" fn lexbor_dec_count(mut n: uint32_t) -> ::core::ffi::c_int {
    if n < 10 as uint32_t {
        return 1 as ::core::ffi::c_int;
    }
    if n < 100 as uint32_t {
        return 2 as ::core::ffi::c_int;
    }
    if n < 1000 as uint32_t {
        return 3 as ::core::ffi::c_int;
    }
    if n < 10000 as uint32_t {
        return 4 as ::core::ffi::c_int;
    }
    if n < 100000 as uint32_t {
        return 5 as ::core::ffi::c_int;
    }
    if n < 1000000 as uint32_t {
        return 6 as ::core::ffi::c_int;
    }
    if n < 10000000 as uint32_t {
        return 7 as ::core::ffi::c_int;
    }
    if n < 100000000 as uint32_t {
        return 8 as ::core::ffi::c_int;
    }
    if n < 1000000000 as uint32_t {
        return 9 as ::core::ffi::c_int;
    }
    return 10 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn lexbor_grisu2_gen(
    mut W: lexbor_diyfp_t,
    mut Mp: lexbor_diyfp_t,
    mut delta: uint64_t,
    mut begin: *mut lxb_char_t,
    mut end: *mut lxb_char_t,
    mut dec_exp: *mut ::core::ffi::c_int,
) -> size_t {
    let mut kappa: ::core::ffi::c_int = 0;
    let mut c: lxb_char_t = 0;
    let mut p: *mut lxb_char_t = ::core::ptr::null_mut::<lxb_char_t>();
    let mut p1: uint32_t = 0;
    let mut d: uint32_t = 0;
    let mut p2: uint64_t = 0;
    let mut tmp: uint64_t = 0;
    let mut one: lexbor_diyfp_t = lexbor_diyfp_t {
        significand: 0,
        exp: 0,
    };
    let mut wp_w: lexbor_diyfp_t = lexbor_diyfp_t {
        significand: 0,
        exp: 0,
    };
    static mut pow10: [uint64_t; 10] = [
        1 as ::core::ffi::c_int as uint64_t,
        10 as ::core::ffi::c_int as uint64_t,
        100 as ::core::ffi::c_int as uint64_t,
        1000 as ::core::ffi::c_int as uint64_t,
        10000 as ::core::ffi::c_int as uint64_t,
        100000 as ::core::ffi::c_int as uint64_t,
        1000000 as ::core::ffi::c_int as uint64_t,
        10000000 as ::core::ffi::c_int as uint64_t,
        100000000 as ::core::ffi::c_int as uint64_t,
        1000000000 as ::core::ffi::c_int as uint64_t,
    ];
    wp_w = lexbor_diyfp_sub(Mp, W);
    one = lexbor_diyfp_t {
        significand: (1 as ::core::ffi::c_int as uint64_t) << -Mp.exp,
        exp: Mp.exp,
    };
    p1 = (Mp.significand >> -one.exp) as uint32_t;
    p2 = Mp.significand & one.significand.wrapping_sub(1 as uint64_t);
    p = begin;
    d = 0 as uint32_t;
    kappa = lexbor_dec_count(p1);
    while kappa > 0 as ::core::ffi::c_int {
        match kappa {
            10 => {
                d = p1.wrapping_div(1000000000 as uint32_t);
                p1 = p1.wrapping_rem(1000000000 as uint32_t);
            }
            9 => {
                d = p1.wrapping_div(100000000 as uint32_t);
                p1 = p1.wrapping_rem(100000000 as uint32_t);
            }
            8 => {
                d = p1.wrapping_div(10000000 as uint32_t);
                p1 = p1.wrapping_rem(10000000 as uint32_t);
            }
            7 => {
                d = p1.wrapping_div(1000000 as uint32_t);
                p1 = p1.wrapping_rem(1000000 as uint32_t);
            }
            6 => {
                d = p1.wrapping_div(100000 as uint32_t);
                p1 = p1.wrapping_rem(100000 as uint32_t);
            }
            5 => {
                d = p1.wrapping_div(10000 as uint32_t);
                p1 = p1.wrapping_rem(10000 as uint32_t);
            }
            4 => {
                d = p1.wrapping_div(1000 as uint32_t);
                p1 = p1.wrapping_rem(1000 as uint32_t);
            }
            3 => {
                d = p1.wrapping_div(100 as uint32_t);
                p1 = p1.wrapping_rem(100 as uint32_t);
            }
            2 => {
                d = p1.wrapping_div(10 as uint32_t);
                p1 = p1.wrapping_rem(10 as uint32_t);
            }
            1 => {
                d = p1;
                p1 = 0 as uint32_t;
            }
            _ => return 0 as size_t,
        }
        if php_zend_type_core::value_is_nonzero(d) || p != begin {
            *p = ('0' as i32 as uint32_t).wrapping_add(d) as lxb_char_t;
            p = p.offset(1 as ::core::ffi::c_int as isize);
            if p == end {
                return p.offset_from(begin) as ::core::ffi::c_long as size_t;
            }
        }
        kappa -= 1;
        tmp = ((p1 as uint64_t) << -one.exp).wrapping_add(p2);
        if tmp <= delta {
            *dec_exp += kappa;
            lexbor_grisu2_round(
                begin,
                p.offset_from(begin) as ::core::ffi::c_long as size_t,
                delta,
                tmp,
                pow10[kappa as usize] << -one.exp,
                wp_w.significand,
            );
            return p.offset_from(begin) as ::core::ffi::c_long as size_t;
        }
    }
    loop {
        p2 = p2.wrapping_mul(10 as uint64_t);
        delta = delta.wrapping_mul(10 as uint64_t);
        c = (p2 >> -one.exp) as ::core::ffi::c_char as lxb_char_t;
        if c as ::core::ffi::c_int != 0 as ::core::ffi::c_int || p != begin {
            *p = ('0' as i32 + c as ::core::ffi::c_int) as lxb_char_t;
            p = p.offset(1 as ::core::ffi::c_int as isize);
            if p == end {
                return p.offset_from(begin) as ::core::ffi::c_long as size_t;
            }
        }
        p2 &= one.significand.wrapping_sub(1 as uint64_t);
        kappa -= 1;
        if !(p2 < delta) {
            continue;
        }
        *dec_exp += kappa;
        tmp = if -kappa < 10 as ::core::ffi::c_int {
            pow10[-kappa as usize]
        } else {
            0 as uint64_t
        };
        lexbor_grisu2_round(
            begin,
            p.offset_from(begin) as ::core::ffi::c_long as size_t,
            delta,
            p2,
            one.significand,
            wp_w.significand.wrapping_mul(tmp),
        );
        break;
    }
    return p.offset_from(begin) as ::core::ffi::c_long as size_t;
}
#[inline]
unsafe extern "C" fn lexbor_diyfp_normalize_boundary(
    mut v: lexbor_diyfp_t,
) -> lexbor_diyfp_t {
    while v.significand & LEXBOR_DBL_HIDDEN_BIT << 1 as ::core::ffi::c_int
        == 0 as uint64_t
    {
        v.significand <<= 1 as ::core::ffi::c_int;
        v.exp -= 1;
    }
    return lexbor_diyfp_shift_left(
        v,
        (LEXBOR_SIGNIFICAND_SHIFT - 2 as ::core::ffi::c_int) as ::core::ffi::c_uint,
    );
}
#[inline]
unsafe extern "C" fn lexbor_diyfp_normalize_boundaries(
    mut v: lexbor_diyfp_t,
    mut minus: *mut lexbor_diyfp_t,
    mut plus: *mut lexbor_diyfp_t,
) {
    let mut pl: lexbor_diyfp_t = lexbor_diyfp_t {
        significand: 0,
        exp: 0,
    };
    let mut mi: lexbor_diyfp_t = lexbor_diyfp_t {
        significand: 0,
        exp: 0,
    };
    pl = lexbor_diyfp_normalize_boundary(lexbor_diyfp_t {
        significand: (v.significand << 1 as ::core::ffi::c_int)
            .wrapping_add(1 as uint64_t),
        exp: v.exp - 1 as ::core::ffi::c_int,
    });
    if v.significand == LEXBOR_DBL_HIDDEN_BIT {
        mi = lexbor_diyfp_t {
            significand: (v.significand << 2 as ::core::ffi::c_int)
                .wrapping_sub(1 as uint64_t),
            exp: v.exp - 2 as ::core::ffi::c_int,
        };
    } else {
        mi = lexbor_diyfp_t {
            significand: (v.significand << 1 as ::core::ffi::c_int)
                .wrapping_sub(1 as uint64_t),
            exp: v.exp - 1 as ::core::ffi::c_int,
        };
    }
    mi.significand <<= mi.exp - pl.exp;
    mi.exp = pl.exp;
    *plus = pl;
    *minus = mi;
}
#[inline]
unsafe extern "C" fn lexbor_grisu2(
    mut value: ::core::ffi::c_double,
    mut begin: *mut lxb_char_t,
    mut end: *mut lxb_char_t,
    mut dec_exp: *mut ::core::ffi::c_int,
) -> size_t {
    let mut v: lexbor_diyfp_t = lexbor_diyfp_t {
        significand: 0,
        exp: 0,
    };
    let mut w_m: lexbor_diyfp_t = lexbor_diyfp_t {
        significand: 0,
        exp: 0,
    };
    let mut w_p: lexbor_diyfp_t = lexbor_diyfp_t {
        significand: 0,
        exp: 0,
    };
    let mut c_mk: lexbor_diyfp_t = lexbor_diyfp_t {
        significand: 0,
        exp: 0,
    };
    let mut W: lexbor_diyfp_t = lexbor_diyfp_t {
        significand: 0,
        exp: 0,
    };
    let mut Wp: lexbor_diyfp_t = lexbor_diyfp_t {
        significand: 0,
        exp: 0,
    };
    let mut Wm: lexbor_diyfp_t = lexbor_diyfp_t {
        significand: 0,
        exp: 0,
    };
    v = lexbor_diyfp_from_d2(value);
    lexbor_diyfp_normalize_boundaries(v, &raw mut w_m, &raw mut w_p);
    c_mk = lexbor_cached_power_bin(w_p.exp, dec_exp);
    W = lexbor_diyfp_mul(lexbor_diyfp_normalize(v), c_mk);
    Wp = lexbor_diyfp_mul(w_p, c_mk);
    Wm = lexbor_diyfp_mul(w_m, c_mk);
    Wm.significand = Wm.significand.wrapping_add(1);
    Wp.significand = Wp.significand.wrapping_sub(1);
    return lexbor_grisu2_gen(
        W,
        Wp,
        Wp.significand.wrapping_sub(Wm.significand),
        begin,
        end,
        dec_exp,
    );
}
#[inline]
unsafe extern "C" fn lexbor_write_exponent(
    mut exp: ::core::ffi::c_int,
    mut begin: *mut lxb_char_t,
    mut end: *mut lxb_char_t,
) -> size_t {
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut len: size_t = 0;
    let mut u32: uint32_t = 0;
    let mut buf: [::core::ffi::c_char; 4] = [0; 4];
    if begin
        .offset(
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as isize,
        )
        .offset(1 as ::core::ffi::c_int as isize) >= end
    {
        return 0 as size_t;
    }
    if exp < 0 as ::core::ffi::c_int {
        *begin = '-' as i32 as lxb_char_t;
        begin = begin.offset(1 as ::core::ffi::c_int as isize);
        exp = -exp;
    } else {
        let fresh0 = begin;
        begin = begin.offset(1);
        *fresh0 = '+' as i32 as lxb_char_t;
    }
    u32 = exp as uint32_t;
    p = (&raw mut buf as *mut ::core::ffi::c_char)
        .offset(
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as isize,
        );
    loop {
        p = p.offset(-1);
        *p = u32.wrapping_rem(10 as uint32_t).wrapping_add('0' as i32 as uint32_t)
            as ::core::ffi::c_char;
        u32 = u32.wrapping_div(10 as uint32_t);
        if !(php_zend_type_core::value_is_nonzero(u32)) {
            break;
        }
    }
    len = (&raw mut buf as *mut ::core::ffi::c_char)
        .offset(
            (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
                .wrapping_sub(1 as usize) as isize,
        )
        .offset_from(p) as ::core::ffi::c_long as size_t;
    memcpy(begin as *mut ::core::ffi::c_void, p as *const ::core::ffi::c_void, len);
    return len.wrapping_add(1 as size_t);
}
#[inline]
unsafe extern "C" fn lexbor_prettify(
    mut begin: *mut lxb_char_t,
    mut end: *mut lxb_char_t,
    mut len: size_t,
    mut dec_exp: ::core::ffi::c_int,
) -> size_t {
    let mut kk: ::core::ffi::c_int = 0;
    let mut offset: ::core::ffi::c_int = 0;
    let mut length: ::core::ffi::c_int = 0;
    let mut size: size_t = 0;
    length = len as ::core::ffi::c_int;
    kk = length + dec_exp;
    if length <= kk && kk <= 21 as ::core::ffi::c_int {
        if kk - length > 0 as ::core::ffi::c_int {
            if (begin.offset(length as isize) as *mut lxb_char_t)
                .offset((kk - length) as isize) < end
            {
                memset(
                    begin.offset(length as isize) as *mut lxb_char_t
                        as *mut ::core::ffi::c_void,
                    '0' as i32,
                    (kk - length) as size_t,
                );
            } else {
                memset(
                    begin.offset(length as isize) as *mut lxb_char_t
                        as *mut ::core::ffi::c_void,
                    '0' as i32,
                    end.offset_from(begin.offset(length as isize) as *mut lxb_char_t)
                        as ::core::ffi::c_long as size_t,
                );
            }
        }
        return kk as size_t;
    } else if (0 as ::core::ffi::c_int) < kk && kk <= 21 as ::core::ffi::c_int {
        if (begin.offset((kk + 1 as ::core::ffi::c_int) as isize) as *mut lxb_char_t)
            .offset((length - kk) as isize) >= end
        {
            return length as size_t;
        }
        memmove(
            begin.offset((kk + 1 as ::core::ffi::c_int) as isize) as *mut lxb_char_t
                as *mut ::core::ffi::c_void,
            begin.offset(kk as isize) as *mut lxb_char_t as *const ::core::ffi::c_void,
            (length - kk) as size_t,
        );
        *begin.offset(kk as isize) = '.' as i32 as lxb_char_t;
        return (length + 1 as ::core::ffi::c_int) as size_t;
    } else if -(6 as ::core::ffi::c_int) < kk && kk <= 0 as ::core::ffi::c_int {
        offset = 2 as ::core::ffi::c_int - kk;
        if (begin.offset(offset as isize) as *mut lxb_char_t).offset(length as isize)
            >= end || begin.offset(2 as ::core::ffi::c_int as isize) >= end
        {
            return length as size_t;
        }
        memmove(
            begin.offset(offset as isize) as *mut lxb_char_t as *mut ::core::ffi::c_void,
            begin as *const ::core::ffi::c_void,
            length as size_t,
        );
        *begin.offset(0 as ::core::ffi::c_int as isize) = '0' as i32 as lxb_char_t;
        *begin.offset(1 as ::core::ffi::c_int as isize) = '.' as i32 as lxb_char_t;
        if offset - 2 as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
            if (begin.offset(2 as ::core::ffi::c_int as isize) as *mut lxb_char_t)
                .offset((offset - 2 as ::core::ffi::c_int) as isize) >= end
            {
                return length as size_t;
            }
            memset(
                begin.offset(2 as ::core::ffi::c_int as isize) as *mut lxb_char_t
                    as *mut ::core::ffi::c_void,
                '0' as i32,
                (offset - 2 as ::core::ffi::c_int) as size_t,
            );
        }
        return (length + offset) as size_t;
    } else if length == 1 as ::core::ffi::c_int {
        if begin.offset(1 as ::core::ffi::c_int as isize) >= end {
            return length as size_t;
        }
        *begin.offset(1 as ::core::ffi::c_int as isize) = 'e' as i32 as lxb_char_t;
        size = lexbor_write_exponent(
            kk - 1 as ::core::ffi::c_int,
            begin.offset(2 as ::core::ffi::c_int as isize) as *mut lxb_char_t,
            end,
        );
        return size.wrapping_add(2 as size_t);
    }
    if (begin.offset(2 as ::core::ffi::c_int as isize) as *mut lxb_char_t)
        .offset((length - 1 as ::core::ffi::c_int) as isize) >= end
    {
        return length as size_t;
    }
    memmove(
        begin.offset(2 as ::core::ffi::c_int as isize) as *mut lxb_char_t
            as *mut ::core::ffi::c_void,
        begin.offset(1 as ::core::ffi::c_int as isize) as *mut lxb_char_t
            as *const ::core::ffi::c_void,
        (length - 1 as ::core::ffi::c_int) as size_t,
    );
    *begin.offset(1 as ::core::ffi::c_int as isize) = '.' as i32 as lxb_char_t;
    *begin.offset((length + 1 as ::core::ffi::c_int) as isize) = 'e' as i32
        as lxb_char_t;
    size = lexbor_write_exponent(
        kk - 1 as ::core::ffi::c_int,
        begin.offset((length + 2 as ::core::ffi::c_int) as isize) as *mut lxb_char_t,
        end,
    );
    return size.wrapping_add(length as size_t).wrapping_add(2 as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn lexbor_dtoa(
    mut value: ::core::ffi::c_double,
    mut begin: *mut lxb_char_t,
    mut len: size_t,
) -> size_t {
    let mut dec_exp: ::core::ffi::c_int = 0;
    let mut minus: ::core::ffi::c_int = 0;
    let mut length: size_t = 0;
    let mut end: *mut lxb_char_t = begin.offset(len as isize);
    if php_zend_type_core::value_is_zero(len) {
        return 0 as size_t;
    }
    minus = 0 as ::core::ffi::c_int;
    if value == 0 as ::core::ffi::c_int as ::core::ffi::c_double {
        *begin = '0' as i32 as lxb_char_t;
        return 1 as size_t;
    }
    if php_zend_type_core::value_is_nonzero(value.is_sign_negative() as ::core::ffi::c_int) {
        *begin = '-' as i32 as lxb_char_t;
        begin = begin.offset(1 as ::core::ffi::c_int as isize);
        if begin == end {
            return 1 as size_t;
        }
        value = -value;
        minus = 1 as ::core::ffi::c_int;
    }
    length = lexbor_grisu2(value, begin, end, &raw mut dec_exp);
    length = lexbor_prettify(begin, end, length, dec_exp);
    return (minus as size_t).wrapping_add(length);
}
