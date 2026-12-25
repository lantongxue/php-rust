extern "C" {
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    static mut bcmath_globals: zend_bcmath_globals;
    fn bc_multiply_vector(
        n1_vector: *const BC_VECTOR,
        n1_arr_size: size_t,
        n2_vector: *const BC_VECTOR,
        n2_arr_size: size_t,
        prod_vector: *mut BC_VECTOR,
        prod_arr_size: size_t,
    );
    fn _bc_rm_leading_zeros(num: bc_num);
    fn bc_write_bcd_representation(value: uint32_t, str: *mut ::core::ffi::c_char);
    fn bc_parse_chunk_chars(str: *const ::core::ffi::c_char) -> BC_VECTOR;
    fn _bc_new_num_nonzeroed_ex(
        length: size_t,
        scale: size_t,
        persistent: bool,
    ) -> bc_num;
    fn _bc_free_num_ex(num: *mut bc_num, persistent: bool);
    fn bc_num2long(num: bc_num) -> ::core::ffi::c_long;
    fn bc_is_zero(num: bc_num) -> bool;
    fn bc_divide(n1: bc_num, n2: bc_num, quot: *mut bc_num, scale: size_t) -> bool;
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
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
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
pub type bc_raise_status = ::core::ffi::c_uint;
pub const BC_RAISE_STATUS_DIVIDE_BY_ZERO: bc_raise_status = 4;
pub const BC_RAISE_STATUS_FULLLEN_IS_OVERFLOW: bc_raise_status = 3;
pub const BC_RAISE_STATUS_SCALE_IS_OVERFLOW: bc_raise_status = 2;
pub const BC_RAISE_STATUS_LEN_IS_OVERFLOW: bc_raise_status = 1;
pub const BC_RAISE_STATUS_OK: bc_raise_status = 0;
pub type BC_VECTOR = uint64_t;
#[inline]
unsafe extern "C" fn bc_multiply_vector_ex(
    mut n1_vector: *mut *mut BC_VECTOR,
    mut n1_arr_size: size_t,
    mut n2_vector: *mut BC_VECTOR,
    mut n2_arr_size: size_t,
    mut result_vector: *mut *mut BC_VECTOR,
) -> size_t {
    let mut result_arr_size: size_t = n1_arr_size.wrapping_add(n2_arr_size);
    bc_multiply_vector(
        *n1_vector,
        n1_arr_size,
        n2_vector,
        n2_arr_size,
        *result_vector,
        result_arr_size,
    );
    while *(*result_vector).offset(result_arr_size.wrapping_sub(1 as size_t) as isize)
        == 0 as BC_VECTOR
    {
        result_arr_size = result_arr_size.wrapping_sub(1);
    }
    let mut tmp: *mut BC_VECTOR = *n1_vector;
    *n1_vector = *result_vector;
    *result_vector = tmp;
    return result_arr_size;
}
#[inline]
unsafe extern "C" fn bc_square_vector_ex(
    mut base_vector: *mut *mut BC_VECTOR,
    mut base_arr_size: size_t,
    mut result_vector: *mut *mut BC_VECTOR,
) -> size_t {
    return bc_multiply_vector_ex(
        base_vector,
        base_arr_size,
        *base_vector,
        base_arr_size,
        result_vector,
    );
}
#[inline]
unsafe extern "C" fn bc_fast_raise(
    mut base_end: *const ::core::ffi::c_char,
    mut exponent: ::core::ffi::c_long,
    mut base_len: size_t,
    mut power_len: size_t,
    mut power_scale: size_t,
    mut power_full_len: size_t,
) -> bc_num {
    let mut base_vector: BC_VECTOR = 0 as BC_VECTOR;
    bc_convert_to_vector(&raw mut base_vector, base_end, base_len);
    while exponent & 1 as ::core::ffi::c_long == 0 as ::core::ffi::c_long {
        base_vector = base_vector.wrapping_mul(base_vector);
        exponent >>= 1 as ::core::ffi::c_int;
    }
    let mut power_vector: BC_VECTOR = base_vector;
    exponent >>= 1 as ::core::ffi::c_int;
    while exponent > 0 as ::core::ffi::c_long {
        base_vector = base_vector.wrapping_mul(base_vector);
        if exponent & 1 as ::core::ffi::c_long == 1 as ::core::ffi::c_long {
            power_vector = power_vector.wrapping_mul(base_vector);
        }
        exponent >>= 1 as ::core::ffi::c_int;
    }
    let mut power: bc_num = _bc_new_num_nonzeroed_ex(
        power_len,
        power_scale,
        0 as ::core::ffi::c_int != 0,
    );
    let mut pptr: *mut ::core::ffi::c_char = (*power).n_value;
    let mut pend: *mut ::core::ffi::c_char = pptr
        .offset(power_full_len as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    while pend >= pptr {
        let fresh1 = pend;
        pend = pend.offset(-1);
        *fresh1 = power_vector.wrapping_rem(BASE as BC_VECTOR) as ::core::ffi::c_char;
        power_vector = power_vector.wrapping_div(BASE as BC_VECTOR);
    }
    return power;
}
unsafe extern "C" fn bc_standard_raise(
    mut base_ptr: *const ::core::ffi::c_char,
    mut base_end: *const ::core::ffi::c_char,
    mut exponent: ::core::ffi::c_long,
    mut base_len: size_t,
    mut power_scale: size_t,
) -> bc_num {
    while php_zend_type_core::value_is_zero(*base_ptr as ::core::ffi::c_int) {
        base_ptr = base_ptr.offset(1);
        base_len = base_len.wrapping_sub(1);
    }
    let mut base_arr_size: size_t = base_len
        .wrapping_add(BC_VECTOR_SIZE as size_t)
        .wrapping_sub(1 as size_t)
        .wrapping_div(BC_VECTOR_SIZE as size_t);
    let mut max_power_arr_size: size_t = base_arr_size.wrapping_mul(exponent as size_t);
    let mut buf: *mut BC_VECTOR = _safe_emalloc(
        max_power_arr_size,
        (::core::mem::size_of::<BC_VECTOR>() as size_t).wrapping_mul(3 as size_t),
        0 as size_t,
    ) as *mut BC_VECTOR;
    let mut base_vector: *mut BC_VECTOR = buf;
    let mut power_vector: *mut BC_VECTOR = base_vector
        .offset(max_power_arr_size as isize);
    let mut tmp_result_vector: *mut BC_VECTOR = power_vector
        .offset(max_power_arr_size as isize);
    bc_convert_to_vector(base_vector, base_end, base_len);
    while exponent & 1 as ::core::ffi::c_long == 0 as ::core::ffi::c_long {
        base_arr_size = bc_square_vector_ex(
            &raw mut base_vector,
            base_arr_size,
            &raw mut tmp_result_vector,
        );
        exponent >>= 1 as ::core::ffi::c_int;
    }
    let mut power_arr_size: size_t = base_arr_size;
    let mut i: size_t = 0 as size_t;
    while i < base_arr_size {
        *power_vector.offset(i as isize) = *base_vector.offset(i as isize);
        i = i.wrapping_add(1);
    }
    exponent >>= 1 as ::core::ffi::c_int;
    while exponent > 0 as ::core::ffi::c_long {
        base_arr_size = bc_square_vector_ex(
            &raw mut base_vector,
            base_arr_size,
            &raw mut tmp_result_vector,
        );
        if exponent & 1 as ::core::ffi::c_long == 1 as ::core::ffi::c_long {
            power_arr_size = bc_multiply_vector_ex(
                &raw mut power_vector,
                power_arr_size,
                base_vector,
                base_arr_size,
                &raw mut tmp_result_vector,
            );
        }
        exponent >>= 1 as ::core::ffi::c_int;
    }
    let mut power_leading_zeros: size_t = 0 as size_t;
    let mut power_len: size_t = 0;
    let mut power_full_len: size_t = power_arr_size
        .wrapping_mul(BC_VECTOR_SIZE as size_t);
    if power_full_len > power_scale {
        power_len = power_full_len.wrapping_sub(power_scale);
    } else {
        power_len = 1 as size_t;
        power_leading_zeros = power_scale
            .wrapping_sub(power_full_len)
            .wrapping_add(1 as size_t);
        power_full_len = power_scale.wrapping_add(1 as size_t);
    }
    let mut power: bc_num = _bc_new_num_nonzeroed_ex(
        power_len,
        power_scale,
        0 as ::core::ffi::c_int != 0,
    );
    let mut pptr: *mut ::core::ffi::c_char = (*power).n_value;
    let mut pend: *mut ::core::ffi::c_char = pptr
        .offset(power_full_len as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    memset(
        pptr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        power_leading_zeros,
    );
    pptr = pptr.offset(power_leading_zeros as isize);
    bc_convert_vector_to_char(power_vector, pptr, pend, power_arr_size);
    _efree(buf as *mut ::core::ffi::c_void);
    return power;
}
#[no_mangle]
pub unsafe extern "C" fn bc_raise(
    mut base: bc_num,
    mut exponent: ::core::ffi::c_long,
    mut result: *mut bc_num,
    mut scale: size_t,
) -> bc_raise_status {
    let mut rscale: size_t = 0;
    let mut is_neg: bool = false;
    if exponent == 0 as ::core::ffi::c_long {
        _bc_free_num_ex(result, 0 as ::core::ffi::c_int != 0);
        *result = bc_copy_num(bcmath_globals._one_);
        return BC_RAISE_STATUS_OK;
    }
    if exponent < 0 as ::core::ffi::c_long {
        is_neg = true_0 != 0;
        exponent = -exponent;
        rscale = scale;
    } else {
        is_neg = false_0 != 0;
        rscale = if (*base).n_scale.wrapping_mul(exponent as size_t)
            > (if scale > (*base).n_scale { scale } else { (*base).n_scale })
        {
            if scale > (*base).n_scale { scale } else { (*base).n_scale }
        } else {
            (*base).n_scale.wrapping_mul(exponent as size_t)
        };
    }
    if bc_is_zero(base) {
        if is_neg {
            return BC_RAISE_STATUS_DIVIDE_BY_ZERO;
        }
        _bc_free_num_ex(result, 0 as ::core::ffi::c_int != 0);
        *result = bc_copy_num(bcmath_globals._zero_);
        return BC_RAISE_STATUS_OK;
    }
    if ((*base).n_len
        > (18446744073709551615 as size_t).wrapping_div(exponent as size_t))
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return BC_RAISE_STATUS_LEN_IS_OVERFLOW;
    }
    if ((*base).n_scale
        > (18446744073709551615 as size_t).wrapping_div(exponent as size_t))
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return BC_RAISE_STATUS_SCALE_IS_OVERFLOW;
    }
    let mut base_len: size_t = (*base).n_len.wrapping_add((*base).n_scale);
    let mut power_len: size_t = (*base).n_len.wrapping_mul(exponent as size_t);
    let mut power_scale: size_t = (*base).n_scale.wrapping_mul(exponent as size_t);
    if (power_len > (18446744073709551615 as size_t).wrapping_sub(power_scale))
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        return BC_RAISE_STATUS_FULLLEN_IS_OVERFLOW;
    }
    let mut power_full_len: size_t = power_len.wrapping_add(power_scale);
    let mut power_sign: sign = PLUS;
    if (*base).n_sign as ::core::ffi::c_uint
        == MINUS as ::core::ffi::c_int as ::core::ffi::c_uint
        && exponent & 1 as ::core::ffi::c_long == 1 as ::core::ffi::c_long
    {
        power_sign = MINUS;
    } else {
        power_sign = PLUS;
    }
    let mut base_end: *const ::core::ffi::c_char = (*base)
        .n_value
        .offset(base_len as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    let mut power: bc_num = ::core::ptr::null_mut::<bc_struct>();
    if base_len <= BC_VECTOR_SIZE as size_t
        && power_full_len <= (BC_VECTOR_SIZE * 2 as ::core::ffi::c_int) as size_t
    {
        power = bc_fast_raise(
            base_end,
            exponent,
            base_len,
            power_len,
            power_scale,
            power_full_len,
        );
    } else {
        power = bc_standard_raise(
            (*base).n_value,
            base_end,
            exponent,
            base_len,
            power_scale,
        );
    }
    _bc_rm_leading_zeros(power);
    if bc_is_zero(power) {
        (*power).n_sign = PLUS;
        (*power).n_scale = 0 as size_t;
    } else {
        (*power).n_sign = power_sign;
    }
    if is_neg {
        if bc_divide(bcmath_globals._one_, power, result, rscale) as ::core::ffi::c_int
            == false_0
        {
            _bc_free_num_ex(&raw mut power, 0 as ::core::ffi::c_int != 0);
            return BC_RAISE_STATUS_DIVIDE_BY_ZERO;
        }
        _bc_free_num_ex(&raw mut power, 0 as ::core::ffi::c_int != 0);
    } else {
        _bc_free_num_ex(result, 0 as ::core::ffi::c_int != 0);
        *result = power;
        (**result).n_scale = if scale > (**result).n_scale {
            (**result).n_scale
        } else {
            scale
        };
        if bc_is_zero(*result) {
            (**result).n_sign = PLUS;
        }
    }
    return BC_RAISE_STATUS_OK;
}
#[no_mangle]
pub unsafe extern "C" fn bc_raise_bc_exponent(
    mut base: bc_num,
    mut expo: bc_num,
    mut result: *mut bc_num,
    mut scale: size_t,
) {
    let mut exponent: ::core::ffi::c_long = bc_num2long(expo);
    exponent == 0 as ::core::ffi::c_long
        && ((*expo).n_len > 1 as size_t
            || *(*expo).n_value.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int != 0 as ::core::ffi::c_int);
    bc_raise(base, exponent, result, scale);
}
pub const BC_VECTOR_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn bc_partial_convert_to_vector(
    mut n: *const ::core::ffi::c_char,
    mut len: size_t,
) -> BC_VECTOR {
    if len == BC_VECTOR_SIZE as size_t {
        return bc_parse_chunk_chars(
            n.offset(-(BC_VECTOR_SIZE as isize)).offset(1 as ::core::ffi::c_int as isize),
        );
    }
    let mut num: BC_VECTOR = 0 as BC_VECTOR;
    let mut digit_base_value: BC_VECTOR = 1 as BC_VECTOR;
    let mut i: size_t = 0 as size_t;
    while i < len {
        num = num.wrapping_add((*n as BC_VECTOR).wrapping_mul(digit_base_value));
        digit_base_value = digit_base_value.wrapping_mul(BASE as BC_VECTOR);
        n = n.offset(-1);
        i = i.wrapping_add(1);
    }
    return num;
}
#[inline]
unsafe extern "C" fn bc_convert_to_vector(
    mut n_vector: *mut BC_VECTOR,
    mut nend: *const ::core::ffi::c_char,
    mut nlen: size_t,
) {
    let mut i: size_t = 0 as size_t;
    while php_zend_type_core::value_is_positive(nlen) {
        let mut len: size_t = if 8 as size_t > nlen { nlen } else { 8 as size_t };
        *n_vector.offset(i as isize) = bc_partial_convert_to_vector(nend, len);
        nend = nend.offset(-(len as isize));
        nlen = nlen.wrapping_sub(len);
        i = i.wrapping_add(1);
    }
}
#[inline]
unsafe extern "C" fn bc_convert_vector_to_char(
    mut vector: *const BC_VECTOR,
    mut nptr: *mut ::core::ffi::c_char,
    mut nend: *mut ::core::ffi::c_char,
    mut arr_size: size_t,
) {
    let mut i: size_t = 0 as size_t;
    while i < arr_size.wrapping_sub(1 as size_t) {
        bc_write_bcd_representation(
            (*vector.offset(i as isize)).wrapping_div(10000 as BC_VECTOR) as uint32_t,
            nend.offset(-(7 as ::core::ffi::c_int as isize)),
        );
        bc_write_bcd_representation(
            (*vector.offset(i as isize)).wrapping_rem(10000 as BC_VECTOR) as uint32_t,
            nend.offset(-(3 as ::core::ffi::c_int as isize)),
        );
        nend = nend.offset(-(8 as ::core::ffi::c_int as isize));
        i = i.wrapping_add(1);
    }
    let mut last: BC_VECTOR = *vector.offset(i as isize);
    while nend >= nptr {
        let fresh0 = nend;
        nend = nend.offset(-1);
        *fresh0 = last.wrapping_rem(BASE as BC_VECTOR) as ::core::ffi::c_char;
        last = last.wrapping_div(BASE as BC_VECTOR);
    }
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const BASE: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn bc_copy_num(mut num: bc_num) -> bc_num {
    (*num).n_refs = (*num).n_refs.wrapping_add(1);
    return num;
}
