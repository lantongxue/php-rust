extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut bcmath_globals: zend_bcmath_globals;
    fn _bc_do_add(n1: bc_num, n2: bc_num) -> bc_num;
    fn _bc_new_num_ex(length: size_t, scale: size_t, persistent: bool) -> bc_num;
    fn _bc_free_num_ex(num: *mut bc_num, persistent: bool);
    fn bc_is_zero(num: bc_num) -> bool;
}
pub type size_t = usize;
pub type sign = ::core::ffi::c_uint;
pub const MINUS: sign = 1;
pub const PLUS: sign = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct bc_struct {
    pub n_len: size_t,
    pub n_scale: size_t,
    pub n_value: *mut ::core::ffi::c_char,
    pub n_refs: ::core::ffi::c_uint,
    pub n_sign: sign,
}
pub type bc_num = *mut bc_struct;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type int64_t = __int64_t;
pub type uint64_t = __uint64_t;
pub type zend_long = int64_t;
pub type zend_ulong = uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_bcmath_globals {
    pub _zero_: bc_num,
    pub _one_: bc_num,
    pub _two_: bc_num,
    pub bc_precision: ::core::ffi::c_int,
    pub arena: *mut ::core::ffi::c_char,
    pub arena_offset: size_t,
}
pub type zend_bcmath_globals = _zend_bcmath_globals;
pub const PHP_ROUND_HALF_UP: zend_long = 1 as zend_long;
pub const PHP_ROUND_HALF_DOWN: zend_long = 2 as zend_long;
pub const PHP_ROUND_HALF_EVEN: zend_long = 3 as zend_long;
pub const PHP_ROUND_HALF_ODD: zend_long = 4 as zend_long;
pub const PHP_ROUND_CEILING: zend_long = 5 as zend_long;
pub const PHP_ROUND_FLOOR: zend_long = 6 as zend_long;
pub const PHP_ROUND_TOWARD_ZERO: zend_long = 7 as zend_long;
pub const PHP_ROUND_AWAY_FROM_ZERO: zend_long = 8 as zend_long;
#[no_mangle]
pub unsafe extern "C" fn bc_round(
    mut num: bc_num,
    mut precision: zend_long,
    mut mode: zend_long,
    mut result: *mut bc_num,
) -> size_t {
    let mut count: size_t = 0;
    let mut current_block: u64;
    _bc_free_num_ex(result, 0 as ::core::ffi::c_int != 0);
    if php_zend_type_core::value_is_negative(precision)
        && (*num).n_len
            < (-(precision + 1 as zend_long) as size_t).wrapping_add(1 as size_t)
    {
        match mode {
            1 | 2 | 3 | 4 | 7 => {
                *result = bc_copy_num(bcmath_globals._zero_);
                return 0 as size_t;
            }
            5 => {
                if (*num).n_sign as ::core::ffi::c_uint
                    == MINUS as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    *result = bc_copy_num(bcmath_globals._zero_);
                    return 0 as size_t;
                }
            }
            6 => {
                if (*num).n_sign as ::core::ffi::c_uint
                    == PLUS as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    *result = bc_copy_num(bcmath_globals._zero_);
                    return 0 as size_t;
                }
            }
            8 => {}
            _ => {
                unreachable!();
            }
        }
        if bc_is_zero(num) {
            *result = bc_copy_num(bcmath_globals._zero_);
            return 0 as size_t;
        }
        let mut magnitude: zend_ulong = (precision as zend_ulong).wrapping_neg();
        *result = _bc_new_num_ex(
            (magnitude as size_t).wrapping_add(1 as size_t),
            0 as size_t,
            0 as ::core::ffi::c_int != 0,
        );
        *(**result).n_value.offset(0 as ::core::ffi::c_int as isize) = 1
            as ::core::ffi::c_char;
        (**result).n_sign = (*num).n_sign;
        return 0 as size_t;
    }
    if php_zend_type_core::value_is_nonnegative(precision) && (*num).n_scale <= precision as size_t {
        if (*num).n_scale == precision as size_t {
            *result = bc_copy_num(num);
        } else if (*num).n_scale < precision as size_t {
            *result = _bc_new_num_ex(
                (*num).n_len,
                precision as size_t,
                0 as ::core::ffi::c_int != 0,
            );
            (**result).n_sign = (*num).n_sign;
            memcpy(
                (**result).n_value as *mut ::core::ffi::c_void,
                (*num).n_value as *const ::core::ffi::c_void,
                (*num).n_len.wrapping_add((*num).n_scale),
            );
        }
        return precision as size_t;
    }
    let mut rounded_len: size_t = (*num).n_len.wrapping_add(precision as size_t);
    if php_zend_type_core::value_is_zero(rounded_len) {
        *result = _bc_new_num_ex(1 as size_t, 0 as size_t, 0 as ::core::ffi::c_int != 0);
    } else {
        *result = _bc_new_num_ex(
            (*num).n_len,
            (if php_zend_type_core::value_is_positive(precision) { precision } else { 0 as zend_long })
                as size_t,
            0 as ::core::ffi::c_int != 0,
        );
        memcpy(
            (**result).n_value as *mut ::core::ffi::c_void,
            (*num).n_value as *const ::core::ffi::c_void,
            rounded_len,
        );
    }
    (**result).n_sign = (*num).n_sign;
    let mut nptr: *const ::core::ffi::c_char = (*num)
        .n_value
        .offset(rounded_len as isize);
    match mode {
        1 => {
            if *nptr as ::core::ffi::c_int >= 5 as ::core::ffi::c_int {
                current_block = 7589470885485902583;
            } else if (*nptr as ::core::ffi::c_int) < 5 as ::core::ffi::c_int {
                current_block = 9885577033082796964;
            } else {
                current_block = 2500484646272006982;
            }
        }
        2 | 3 | 4 => {
            if *nptr as ::core::ffi::c_int > 5 as ::core::ffi::c_int {
                current_block = 7589470885485902583;
            } else if (*nptr as ::core::ffi::c_int) < 5 as ::core::ffi::c_int {
                current_block = 9885577033082796964;
            } else {
                current_block = 2500484646272006982;
            }
        }
        5 => {
            if (*num).n_sign as ::core::ffi::c_uint
                != PLUS as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                current_block = 9885577033082796964;
            } else if php_zend_type_core::value_is_positive(*nptr as ::core::ffi::c_int) {
                current_block = 7589470885485902583;
            } else {
                current_block = 2500484646272006982;
            }
        }
        6 => {
            if (*num).n_sign as ::core::ffi::c_uint
                != MINUS as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                current_block = 9885577033082796964;
            } else if php_zend_type_core::value_is_positive(*nptr as ::core::ffi::c_int) {
                current_block = 7589470885485902583;
            } else {
                current_block = 2500484646272006982;
            }
        }
        7 => {
            current_block = 9885577033082796964;
        }
        8 => {
            if php_zend_type_core::value_is_positive(*nptr as ::core::ffi::c_int) {
                current_block = 7589470885485902583;
            } else {
                current_block = 2500484646272006982;
            }
        }
        _ => {
            unreachable!();
        }
    }
    match current_block {
        2500484646272006982 => {
            count = (*num)
                .n_len
                .wrapping_add((*num).n_scale)
                .wrapping_sub(rounded_len)
                .wrapping_sub(1 as size_t);
            nptr = nptr.offset(1);
            while php_zend_type_core::value_is_positive(count)
                && php_zend_type_core::value_is_zero(*nptr as ::core::ffi::c_int)
            {
                count = count.wrapping_sub(1);
                nptr = nptr.offset(1);
            }
            if php_zend_type_core::value_is_positive(count) {
                current_block = 7589470885485902583;
            } else {
                match mode {
                    2 | 5 | 6 | 8 => {
                        current_block = 9885577033082796964;
                    }
                    3 => {
                        current_block = 13745456976215313934;
                        match current_block {
                            14502579433443793736 => {
                                unreachable!();
                            }
                            5827410035518493074 => {
                                if php_zend_type_core::value_is_nonzero(rounded_len)
                                    && *(*num)
                                        .n_value
                                        .offset(rounded_len.wrapping_sub(1 as size_t) as isize)
                                        as ::core::ffi::c_int % 2 as ::core::ffi::c_int
                                        == 1 as ::core::ffi::c_int
                                {
                                    current_block = 9885577033082796964;
                                } else {
                                    current_block = 7589470885485902583;
                                }
                            }
                            _ => {
                                if php_zend_type_core::value_is_zero(rounded_len)
                                    || *(*num)
                                        .n_value
                                        .offset(rounded_len.wrapping_sub(1 as size_t) as isize)
                                        as ::core::ffi::c_int % 2 as ::core::ffi::c_int
                                        == 0 as ::core::ffi::c_int
                                {
                                    current_block = 9885577033082796964;
                                } else {
                                    current_block = 7589470885485902583;
                                }
                            }
                        }
                    }
                    4 => {
                        current_block = 5827410035518493074;
                        match current_block {
                            14502579433443793736 => {
                                unreachable!();
                            }
                            5827410035518493074 => {
                                if php_zend_type_core::value_is_nonzero(rounded_len)
                                    && *(*num)
                                        .n_value
                                        .offset(rounded_len.wrapping_sub(1 as size_t) as isize)
                                        as ::core::ffi::c_int % 2 as ::core::ffi::c_int
                                        == 1 as ::core::ffi::c_int
                                {
                                    current_block = 9885577033082796964;
                                } else {
                                    current_block = 7589470885485902583;
                                }
                            }
                            _ => {
                                if php_zend_type_core::value_is_zero(rounded_len)
                                    || *(*num)
                                        .n_value
                                        .offset(rounded_len.wrapping_sub(1 as size_t) as isize)
                                        as ::core::ffi::c_int % 2 as ::core::ffi::c_int
                                        == 0 as ::core::ffi::c_int
                                {
                                    current_block = 9885577033082796964;
                                } else {
                                    current_block = 7589470885485902583;
                                }
                            }
                        }
                    }
                    _ => {
                        current_block = 14502579433443793736;
                        match current_block {
                            14502579433443793736 => {
                                unreachable!();
                            }
                            5827410035518493074 => {
                                if php_zend_type_core::value_is_nonzero(rounded_len)
                                    && *(*num)
                                        .n_value
                                        .offset(rounded_len.wrapping_sub(1 as size_t) as isize)
                                        as ::core::ffi::c_int % 2 as ::core::ffi::c_int
                                        == 1 as ::core::ffi::c_int
                                {
                                    current_block = 9885577033082796964;
                                } else {
                                    current_block = 7589470885485902583;
                                }
                            }
                            _ => {
                                if php_zend_type_core::value_is_zero(rounded_len)
                                    || *(*num)
                                        .n_value
                                        .offset(rounded_len.wrapping_sub(1 as size_t) as isize)
                                        as ::core::ffi::c_int % 2 as ::core::ffi::c_int
                                        == 0 as ::core::ffi::c_int
                                {
                                    current_block = 9885577033082796964;
                                } else {
                                    current_block = 7589470885485902583;
                                }
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    match current_block {
        7589470885485902583 => {
            let mut tmp: bc_num = ::core::ptr::null_mut::<bc_struct>();
            if php_zend_type_core::value_is_zero(rounded_len) {
                tmp = _bc_new_num_ex(
                    (*num).n_len.wrapping_add(1 as size_t),
                    0 as size_t,
                    0 as ::core::ffi::c_int != 0,
                );
                *(*tmp).n_value.offset(0 as ::core::ffi::c_int as isize) = 1
                    as ::core::ffi::c_char;
                (*tmp).n_sign = (*num).n_sign;
            } else {
                let mut scaled_one: bc_num = _bc_new_num_ex(
                    (**result).n_len,
                    (**result).n_scale,
                    0 as ::core::ffi::c_int != 0,
                );
                *(*scaled_one)
                    .n_value
                    .offset(rounded_len.wrapping_sub(1 as size_t) as isize) = 1
                    as ::core::ffi::c_char;
                tmp = _bc_do_add(*result, scaled_one);
                (*tmp).n_sign = (**result).n_sign;
                _bc_free_num_ex(&raw mut scaled_one, 0 as ::core::ffi::c_int != 0);
            }
            _bc_free_num_ex(result, 0 as ::core::ffi::c_int != 0);
            *result = tmp;
        }
        _ => {}
    }
    let mut scale: size_t = (**result).n_scale;
    if bc_is_zero(*result) {
        (**result).n_sign = PLUS;
        (**result).n_scale = 0 as size_t;
    }
    return scale;
}
#[inline]
unsafe extern "C" fn bc_copy_num(mut num: bc_num) -> bc_num {
    (*num).n_refs = (*num).n_refs.wrapping_add(1);
    return num;
}
