extern "C" {
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn __ctype_toupper_loc() -> *mut *const __int32_t;
}
pub type __int32_t = i32;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed = 8;
pub const _ISpunct: C2RustUnnamed = 4;
pub const _IScntrl: C2RustUnnamed = 2;
pub const _ISblank: C2RustUnnamed = 1;
pub const _ISgraph: C2RustUnnamed = 32768;
pub const _ISprint: C2RustUnnamed = 16384;
pub const _ISspace: C2RustUnnamed = 8192;
pub const _ISxdigit: C2RustUnnamed = 4096;
pub const _ISdigit: C2RustUnnamed = 2048;
pub const _ISalpha: C2RustUnnamed = 1024;
pub const _ISlower: C2RustUnnamed = 512;
pub const _ISupper: C2RustUnnamed = 256;
pub type size_t = usize;
#[inline]
unsafe extern "C" fn toupper(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_toupper_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}
unsafe extern "C" fn compare_right(
    mut a: *mut *const ::core::ffi::c_char,
    mut aend: *const ::core::ffi::c_char,
    mut b: *mut *const ::core::ffi::c_char,
    mut bend: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut bias: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    loop {
        if (*a == aend
            || *(*__ctype_b_loc())
                .offset(**a as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                == 0)
            && (*b == bend
                || *(*__ctype_b_loc())
                    .offset(**b as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    == 0)
        {
            return bias;
        } else if *a == aend
            || *(*__ctype_b_loc())
                .offset(**a as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                == 0
        {
            return -(1 as ::core::ffi::c_int);
        } else if *b == bend
            || *(*__ctype_b_loc())
                .offset(**b as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                == 0
        {
            return 1 as ::core::ffi::c_int;
        } else if (**a as ::core::ffi::c_int) < **b as ::core::ffi::c_int {
            if bias == 0 {
                bias = -(1 as ::core::ffi::c_int);
            }
        } else if **a as ::core::ffi::c_int > **b as ::core::ffi::c_int {
            if bias == 0 {
                bias = 1 as ::core::ffi::c_int;
            }
        }
        *a = (*a).offset(1);
        *b = (*b).offset(1);
    }
}
unsafe extern "C" fn compare_left(
    mut a: *mut *const ::core::ffi::c_char,
    mut aend: *const ::core::ffi::c_char,
    mut b: *mut *const ::core::ffi::c_char,
    mut bend: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    loop {
        if (*a == aend
            || *(*__ctype_b_loc())
                .offset(**a as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                == 0)
            && (*b == bend
                || *(*__ctype_b_loc())
                    .offset(**b as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    == 0)
        {
            return 0 as ::core::ffi::c_int;
        } else if *a == aend
            || *(*__ctype_b_loc())
                .offset(**a as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                == 0
        {
            return -(1 as ::core::ffi::c_int);
        } else if *b == bend
            || *(*__ctype_b_loc())
                .offset(**b as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                == 0
        {
            return 1 as ::core::ffi::c_int;
        } else if (**a as ::core::ffi::c_int) < **b as ::core::ffi::c_int {
            return -(1 as ::core::ffi::c_int);
        } else if **a as ::core::ffi::c_int > **b as ::core::ffi::c_int {
            return 1 as ::core::ffi::c_int;
        }
        *a = (*a).offset(1);
        *b = (*b).offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn strnatcmp_ex(
    mut a: *const ::core::ffi::c_char,
    mut a_len: size_t,
    mut b: *const ::core::ffi::c_char,
    mut b_len: size_t,
    mut is_case_insensitive: bool,
) -> ::core::ffi::c_int {
    let mut ca: ::core::ffi::c_uchar = 0;
    let mut cb: ::core::ffi::c_uchar = 0;
    let mut ap: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut bp: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut aend: *const ::core::ffi::c_char = a.offset(a_len as isize);
    let mut bend: *const ::core::ffi::c_char = b.offset(b_len as isize);
    let mut fractional: ::core::ffi::c_int = 0;
    let mut result: ::core::ffi::c_int = 0;
    if a_len == 0 as size_t || b_len == 0 as size_t {
        return if a_len == b_len {
            0 as ::core::ffi::c_int
        } else if a_len > b_len {
            1 as ::core::ffi::c_int
        } else {
            -(1 as ::core::ffi::c_int)
        };
    }
    ap = a;
    bp = b;
    ca = *ap as ::core::ffi::c_uchar;
    cb = *bp as ::core::ffi::c_uchar;
    while ca as ::core::ffi::c_int == '0' as i32
        && ap.offset(1 as ::core::ffi::c_int as isize) < aend
        && *(*__ctype_b_loc()).offset(*ap.offset(1 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_uchar as ::core::ffi::c_int
            as isize) as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
    {
        ap = ap.offset(1);
        ca = *ap as ::core::ffi::c_uchar;
    }
    while cb as ::core::ffi::c_int == '0' as i32
        && bp.offset(1 as ::core::ffi::c_int as isize) < bend
        && *(*__ctype_b_loc()).offset(*bp.offset(1 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_uchar as ::core::ffi::c_int
            as isize) as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
    {
        bp = bp.offset(1);
        cb = *bp as ::core::ffi::c_uchar;
    }
    loop {
        while *(*__ctype_b_loc()).offset(ca as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
        {
            ap = ap.offset(1);
            ca = *ap as ::core::ffi::c_uchar;
        }
        while *(*__ctype_b_loc()).offset(cb as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
        {
            bp = bp.offset(1);
            cb = *bp as ::core::ffi::c_uchar;
        }
        if *(*__ctype_b_loc()).offset(ca as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
            && *(*__ctype_b_loc()).offset(cb as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                != 0
        {
            fractional = (ca as ::core::ffi::c_int == '0' as i32
                || cb as ::core::ffi::c_int == '0' as i32)
                as ::core::ffi::c_int;
            if fractional != 0 {
                result = compare_left(&raw mut ap, aend, &raw mut bp, bend);
            } else {
                result = compare_right(&raw mut ap, aend, &raw mut bp, bend);
            }
            if result != 0 as ::core::ffi::c_int {
                return result;
            } else if ap == aend && bp == bend {
                return 0 as ::core::ffi::c_int;
            } else if ap == aend {
                return -(1 as ::core::ffi::c_int);
            } else if bp == bend {
                return 1 as ::core::ffi::c_int;
            } else {
                ca = *ap as ::core::ffi::c_uchar;
                cb = *bp as ::core::ffi::c_uchar;
            }
        }
        if is_case_insensitive {
            ca = ({
                let mut __res: ::core::ffi::c_int = 0;
                if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize {
                    if 0 != 0 {
                        let mut __c: ::core::ffi::c_int = ca as ::core::ffi::c_int;
                        __res = (if __c < -(128 as ::core::ffi::c_int)
                            || __c > 255 as ::core::ffi::c_int
                        {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                    } else {
                        __res = toupper(ca as ::core::ffi::c_int);
                    }
                } else {
                    __res = *(*__ctype_toupper_loc()).offset(ca as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int;
                }
                __res
            }) as ::core::ffi::c_uchar;
            cb = ({
                let mut __res: ::core::ffi::c_int = 0;
                if ::core::mem::size_of::<::core::ffi::c_uchar>() as usize > 1 as usize {
                    if 0 != 0 {
                        let mut __c: ::core::ffi::c_int = cb as ::core::ffi::c_int;
                        __res = (if __c < -(128 as ::core::ffi::c_int)
                            || __c > 255 as ::core::ffi::c_int
                        {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                    } else {
                        __res = toupper(cb as ::core::ffi::c_int);
                    }
                } else {
                    __res = *(*__ctype_toupper_loc()).offset(cb as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int;
                }
                __res
            }) as ::core::ffi::c_uchar;
        }
        if (ca as ::core::ffi::c_int) < cb as ::core::ffi::c_int {
            return -(1 as ::core::ffi::c_int);
        } else if ca as ::core::ffi::c_int > cb as ::core::ffi::c_int {
            return 1 as ::core::ffi::c_int;
        }
        ap = ap.offset(1);
        bp = bp.offset(1);
        if ap >= aend && bp >= bend {
            return 0 as ::core::ffi::c_int;
        } else if ap >= aend {
            return -(1 as ::core::ffi::c_int);
        } else if bp >= bend {
            return 1 as ::core::ffi::c_int;
        }
        ca = *ap as ::core::ffi::c_uchar;
        cb = *bp as ::core::ffi::c_uchar;
    }
}
