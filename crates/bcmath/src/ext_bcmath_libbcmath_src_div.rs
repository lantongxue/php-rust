extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    static mut bcmath_globals: zend_bcmath_globals;
    fn _bc_do_compare(
        n1: bc_num,
        n2: bc_num,
        scale: size_t,
        use_sign: bool,
    ) -> bcmath_compare_result;
    fn _bc_rm_leading_zeros(num: bc_num);
    fn bc_write_bcd_representation(value: uint32_t, str: *mut ::core::ffi::c_char);
    fn bc_parse_chunk_chars(str: *const ::core::ffi::c_char) -> BC_VECTOR;
    fn _bc_new_num_nonzeroed_ex(
        length: size_t,
        scale: size_t,
        persistent: bool,
    ) -> bc_num;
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
pub type bcmath_compare_result = ::core::ffi::c_int;
pub const BCMATH_RIGHT_GREATER: bcmath_compare_result = -1;
pub const BCMATH_LEFT_GREATER: bcmath_compare_result = 1;
pub const BCMATH_EQUAL: bcmath_compare_result = 0;
pub type BC_VECTOR = uint64_t;
#[inline]
unsafe extern "C" fn bc_fast_div(
    mut numerator_vectors: *mut BC_VECTOR,
    mut numerator_arr_size: size_t,
    mut divisor_vector: BC_VECTOR,
    mut quot_vectors: *mut BC_VECTOR,
    mut quot_arr_size: size_t,
) {
    let mut numerator_top_index: size_t = numerator_arr_size.wrapping_sub(1 as size_t);
    let mut quot_top_index: size_t = quot_arr_size.wrapping_sub(1 as size_t);
    let mut i: size_t = 0 as size_t;
    while i < quot_top_index {
        if *numerator_vectors.offset(numerator_top_index.wrapping_sub(i) as isize)
            < divisor_vector
        {
            *quot_vectors.offset(quot_top_index.wrapping_sub(i) as isize) = 0
                as BC_VECTOR;
            let ref mut fresh8 = *numerator_vectors
                .offset(
                    numerator_top_index.wrapping_sub(i).wrapping_sub(1 as size_t)
                        as isize,
                );
            *fresh8 = (*fresh8)
                .wrapping_add(
                    (*numerator_vectors
                        .offset(numerator_top_index.wrapping_sub(i) as isize))
                        .wrapping_mul(BC_VECTOR_BOUNDARY_NUM),
                );
        } else {
            *quot_vectors.offset(quot_top_index.wrapping_sub(i) as isize) = (*numerator_vectors
                .offset(numerator_top_index.wrapping_sub(i) as isize))
                .wrapping_div(divisor_vector);
            let ref mut fresh9 = *numerator_vectors
                .offset(numerator_top_index.wrapping_sub(i) as isize);
            *fresh9 = (*fresh9)
                .wrapping_sub(
                    divisor_vector
                        .wrapping_mul(
                            *quot_vectors.offset(quot_top_index.wrapping_sub(i) as isize),
                        ),
                );
            let ref mut fresh10 = *numerator_vectors
                .offset(
                    numerator_top_index.wrapping_sub(i).wrapping_sub(1 as size_t)
                        as isize,
                );
            *fresh10 = (*fresh10)
                .wrapping_add(
                    (*numerator_vectors
                        .offset(numerator_top_index.wrapping_sub(i) as isize))
                        .wrapping_mul(BC_VECTOR_BOUNDARY_NUM),
                );
            *numerator_vectors.offset(numerator_top_index.wrapping_sub(i) as isize) = 0
                as BC_VECTOR;
        }
        i = i.wrapping_add(1);
    }
    *quot_vectors.offset(0 as ::core::ffi::c_int as isize) = (*numerator_vectors
        .offset(0 as ::core::ffi::c_int as isize))
        .wrapping_div(divisor_vector);
}
#[inline]
unsafe extern "C" fn bc_standard_div(
    mut numerator_vectors: *mut BC_VECTOR,
    mut numerator_arr_size: size_t,
    mut divisor_vectors: *const BC_VECTOR,
    mut divisor_arr_size: size_t,
    mut divisor_len: size_t,
    mut quot_vectors: *mut BC_VECTOR,
    mut quot_arr_size: size_t,
) {
    let mut numerator_top_index: size_t = numerator_arr_size.wrapping_sub(1 as size_t);
    let mut divisor_top_index: size_t = divisor_arr_size.wrapping_sub(1 as size_t);
    let mut quot_top_index: size_t = quot_arr_size.wrapping_sub(1 as size_t);
    let mut div_carry: BC_VECTOR = 0 as BC_VECTOR;
    let mut divisor_top_digits: size_t = divisor_len
        .wrapping_rem(BC_VECTOR_SIZE as size_t);
    if php_zend_type_core::value_is_zero(divisor_top_digits) {
        divisor_top_digits = BC_VECTOR_SIZE as size_t;
    }
    let mut high_part_shift: size_t = BC_POW_10_LUT[(BC_VECTOR_SIZE as size_t)
        .wrapping_sub(divisor_top_digits)
        .wrapping_add(1 as size_t) as usize] as size_t;
    let mut low_part_shift: size_t = BC_POW_10_LUT[divisor_top_digits
        .wrapping_sub(1 as size_t) as usize] as size_t;
    let mut divisor_high_part: BC_VECTOR = (*divisor_vectors
        .offset(divisor_top_index as isize))
        .wrapping_mul(high_part_shift as BC_VECTOR)
        .wrapping_add(
            (*divisor_vectors
                .offset(divisor_top_index.wrapping_sub(1 as size_t) as isize))
                .wrapping_div(low_part_shift as BC_VECTOR),
        );
    let mut i: size_t = 0 as size_t;
    while i < quot_arr_size {
        let mut numerator_high_part: BC_VECTOR = (*numerator_vectors
            .offset(numerator_top_index.wrapping_sub(i) as isize))
            .wrapping_mul(high_part_shift as BC_VECTOR)
            .wrapping_add(
                (*numerator_vectors
                    .offset(
                        numerator_top_index.wrapping_sub(i).wrapping_sub(1 as size_t)
                            as isize,
                    ))
                    .wrapping_div(low_part_shift as BC_VECTOR),
            );
        numerator_high_part = (numerator_high_part as ::core::ffi::c_ulong)
            .wrapping_add(
                div_carry
                    .wrapping_mul(BC_VECTOR_BOUNDARY_NUM)
                    .wrapping_mul(high_part_shift as BC_VECTOR) as ::core::ffi::c_ulong,
            ) as BC_VECTOR as BC_VECTOR;
        if numerator_high_part < divisor_high_part {
            *quot_vectors.offset(quot_top_index.wrapping_sub(i) as isize) = 0
                as BC_VECTOR;
            div_carry = *numerator_vectors
                .offset(numerator_top_index.wrapping_sub(i) as isize);
            *numerator_vectors.offset(numerator_top_index.wrapping_sub(i) as isize) = 0
                as BC_VECTOR;
        } else {
            let mut quot_guess: BC_VECTOR = numerator_high_part
                .wrapping_div(divisor_high_part);
            let ref mut fresh1 = *numerator_vectors
                .offset(numerator_top_index.wrapping_sub(i) as isize);
            *fresh1 = (*fresh1)
                .wrapping_add(div_carry.wrapping_mul(BC_VECTOR_BOUNDARY_NUM));
            if php_zend_type_core::value_is_zero(quot_guess) {
                *quot_vectors.offset(quot_top_index.wrapping_sub(i) as isize) = 0
                    as BC_VECTOR;
                div_carry = *numerator_vectors
                    .offset(numerator_top_index.wrapping_sub(i) as isize);
                *numerator_vectors
                    .offset(numerator_top_index.wrapping_sub(i) as isize) = 0
                    as BC_VECTOR;
            } else {
                let mut sub: BC_VECTOR = 0;
                let mut borrow: BC_VECTOR = 0 as BC_VECTOR;
                let mut numerator_calc_bottom: *mut BC_VECTOR = numerator_vectors
                    .offset(numerator_arr_size as isize)
                    .offset(-(divisor_arr_size as isize))
                    .offset(-(i as isize));
                let mut j: size_t = 0;
                j = 0 as size_t;
                while j < divisor_arr_size.wrapping_sub(1 as size_t) {
                    sub = (*divisor_vectors.offset(j as isize))
                        .wrapping_mul(quot_guess)
                        .wrapping_add(borrow);
                    let mut sub_low: BC_VECTOR = sub
                        .wrapping_rem(BC_VECTOR_BOUNDARY_NUM);
                    borrow = sub.wrapping_div(BC_VECTOR_BOUNDARY_NUM);
                    if *numerator_calc_bottom.offset(j as isize) >= sub_low {
                        let ref mut fresh2 = *numerator_calc_bottom.offset(j as isize);
                        *fresh2 = (*fresh2).wrapping_sub(sub_low);
                    } else {
                        let ref mut fresh3 = *numerator_calc_bottom.offset(j as isize);
                        *fresh3 = (*fresh3)
                            .wrapping_add(BC_VECTOR_BOUNDARY_NUM.wrapping_sub(sub_low));
                        borrow = borrow.wrapping_add(1);
                    }
                    j = j.wrapping_add(1);
                }
                sub = (*divisor_vectors.offset(j as isize))
                    .wrapping_mul(quot_guess)
                    .wrapping_add(borrow);
                let mut neg_remainder: bool = *numerator_calc_bottom.offset(j as isize)
                    < sub;
                let ref mut fresh4 = *numerator_calc_bottom.offset(j as isize);
                *fresh4 = (*fresh4).wrapping_sub(sub);
                let mut carry: BC_VECTOR = 0 as BC_VECTOR;
                if neg_remainder {
                    quot_guess = quot_guess.wrapping_sub(1);
                    j = 0 as size_t;
                    while j < divisor_arr_size.wrapping_sub(1 as size_t) {
                        let ref mut fresh5 = *numerator_calc_bottom.offset(j as isize);
                        *fresh5 = (*fresh5)
                            .wrapping_add(
                                (*divisor_vectors.offset(j as isize)).wrapping_add(carry),
                            );
                        carry = (*numerator_calc_bottom.offset(j as isize))
                            .wrapping_div(BC_VECTOR_BOUNDARY_NUM);
                        let ref mut fresh6 = *numerator_calc_bottom.offset(j as isize);
                        *fresh6 = (*fresh6).wrapping_rem(BC_VECTOR_BOUNDARY_NUM);
                        j = j.wrapping_add(1);
                    }
                    let ref mut fresh7 = *numerator_calc_bottom.offset(j as isize);
                    *fresh7 = (*fresh7)
                        .wrapping_add(
                            (*divisor_vectors.offset(j as isize)).wrapping_add(carry),
                        );
                }
                *quot_vectors.offset(quot_top_index.wrapping_sub(i) as isize) = quot_guess;
                div_carry = *numerator_vectors
                    .offset(numerator_top_index.wrapping_sub(i) as isize);
                *numerator_vectors
                    .offset(numerator_top_index.wrapping_sub(i) as isize) = 0
                    as BC_VECTOR;
            }
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn bc_do_div(
    mut numerator: *const ::core::ffi::c_char,
    mut numerator_size: size_t,
    mut numerator_readable_size: size_t,
    mut divisor: *const ::core::ffi::c_char,
    mut divisor_size: size_t,
    mut quot: *mut bc_num,
    mut quot_size: size_t,
) {
    let mut numerator_arr_size: size_t = numerator_size
        .wrapping_add(BC_VECTOR_SIZE as size_t)
        .wrapping_sub(1 as size_t)
        .wrapping_div(BC_VECTOR_SIZE as size_t);
    let mut divisor_arr_size: size_t = divisor_size
        .wrapping_add(BC_VECTOR_SIZE as size_t)
        .wrapping_sub(1 as size_t)
        .wrapping_div(BC_VECTOR_SIZE as size_t);
    let mut quot_arr_size: size_t = numerator_arr_size
        .wrapping_sub(divisor_arr_size)
        .wrapping_add(1 as size_t);
    let mut quot_real_arr_size: size_t = if quot_arr_size
        > quot_size
            .wrapping_add(8 as size_t)
            .wrapping_sub(1 as size_t)
            .wrapping_div(8 as size_t)
    {
        quot_size
            .wrapping_add(8 as size_t)
            .wrapping_sub(1 as size_t)
            .wrapping_div(8 as size_t)
    } else {
        quot_arr_size
    };
    let mut stack_vectors: [BC_VECTOR; 8] = [0; 8];
    let mut allocation_arr_size: size_t = numerator_arr_size
        .wrapping_add(divisor_arr_size)
        .wrapping_add(quot_arr_size);
    let mut numerator_vectors: *mut BC_VECTOR = ::core::ptr::null_mut::<BC_VECTOR>();
    if allocation_arr_size <= BC_STACK_VECTOR_SIZE as size_t {
        numerator_vectors = &raw mut stack_vectors as *mut BC_VECTOR;
    } else {
        numerator_vectors = _safe_emalloc(
            allocation_arr_size,
            ::core::mem::size_of::<BC_VECTOR>() as size_t,
            0 as size_t,
        ) as *mut BC_VECTOR;
    }
    let mut divisor_vectors: *mut BC_VECTOR = numerator_vectors
        .offset(numerator_arr_size as isize);
    let mut quot_vectors: *mut BC_VECTOR = divisor_vectors
        .offset(divisor_arr_size as isize);
    let mut numerator_extension: size_t = if numerator_size > numerator_readable_size {
        numerator_size.wrapping_sub(numerator_readable_size)
    } else {
        0 as size_t
    };
    let mut numerator_use_size: size_t = numerator_size
        .wrapping_sub(numerator_extension);
    let mut numerator_end: *const ::core::ffi::c_char = numerator
        .offset(numerator_use_size as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    bc_convert_to_vector_with_zero_pad(
        numerator_vectors,
        numerator_end,
        numerator_use_size,
        numerator_extension,
    );
    let mut divisor_end: *const ::core::ffi::c_char = divisor
        .offset(divisor_size as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    bc_convert_to_vector(divisor_vectors, divisor_end, divisor_size);
    if php_zend_type_core::value_is_one(divisor_arr_size) {
        bc_fast_div(
            numerator_vectors,
            numerator_arr_size,
            *divisor_vectors.offset(0 as ::core::ffi::c_int as isize),
            quot_vectors,
            quot_arr_size,
        );
    } else {
        bc_standard_div(
            numerator_vectors,
            numerator_arr_size,
            divisor_vectors,
            divisor_arr_size,
            divisor_size,
            quot_vectors,
            quot_arr_size,
        );
    }
    let mut qptr: *mut ::core::ffi::c_char = (**quot).n_value;
    let mut qend: *mut ::core::ffi::c_char = qptr
        .offset((**quot).n_len as isize)
        .offset((**quot).n_scale as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    bc_convert_vector_to_char(quot_vectors, qptr, qend, quot_real_arr_size);
    if allocation_arr_size > BC_STACK_VECTOR_SIZE as size_t {
        _efree(numerator_vectors as *mut ::core::ffi::c_void);
    }
}
#[inline]
unsafe extern "C" fn bc_divide_by_one(
    mut numerator: bc_num,
    mut quot: *mut bc_num,
    mut quot_scale: size_t,
) {
    quot_scale = if (*numerator).n_scale > quot_scale {
        quot_scale
    } else {
        (*numerator).n_scale
    };
    *quot = _bc_new_num_nonzeroed_ex(
        (*numerator).n_len,
        quot_scale,
        0 as ::core::ffi::c_int != 0,
    );
    let mut qptr: *mut ::core::ffi::c_char = (**quot).n_value;
    memcpy(
        qptr as *mut ::core::ffi::c_void,
        (*numerator).n_value as *const ::core::ffi::c_void,
        (*numerator).n_len.wrapping_add(quot_scale),
    );
}
#[inline]
unsafe extern "C" fn bc_divide_by_pow_10(
    mut numeratorptr: *const ::core::ffi::c_char,
    mut numerator_readable_size: size_t,
    mut quot: *mut bc_num,
    mut quot_size: size_t,
    mut quot_scale: size_t,
) {
    let mut qptr: *mut ::core::ffi::c_char = (**quot).n_value;
    let mut i: size_t = quot_size;
    while i <= quot_scale {
        let fresh11 = qptr;
        qptr = qptr.offset(1);
        *fresh11 = 0 as ::core::ffi::c_char;
        i = i.wrapping_add(1);
    }
    let mut numerator_use_size: size_t = if quot_size > numerator_readable_size {
        numerator_readable_size
    } else {
        quot_size
    };
    memcpy(
        qptr as *mut ::core::ffi::c_void,
        numeratorptr as *const ::core::ffi::c_void,
        numerator_use_size,
    );
    qptr = qptr.offset(numerator_use_size as isize);
    if numerator_use_size < (**quot).n_len {
        let mut i_0: size_t = numerator_use_size;
        while i_0 < (**quot).n_len {
            let fresh12 = qptr;
            qptr = qptr.offset(1);
            *fresh12 = 0 as ::core::ffi::c_char;
            i_0 = i_0.wrapping_add(1);
        }
        (**quot).n_scale = 0 as size_t;
    } else {
        let mut qend: *mut ::core::ffi::c_char = (**quot)
            .n_value
            .offset((**quot).n_len as isize)
            .offset((**quot).n_scale as isize);
        (**quot).n_scale = (**quot)
            .n_scale
            .wrapping_sub(qend.offset_from(qptr) as ::core::ffi::c_long as size_t);
    };
}
#[no_mangle]
pub unsafe extern "C" fn bc_divide(
    mut numerator: bc_num,
    mut divisor: bc_num,
    mut quot: *mut bc_num,
    mut scale: size_t,
) -> bool {
    let mut numeratorptr: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut numerator_size: size_t = 0;
    let mut divisorptr: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut divisor_size: size_t = 0;
    let mut numerator_leading_zeros: size_t = 0;
    let mut divisor_trailing_zeros: size_t = 0;
    let mut quot_size: size_t = 0;
    let mut numerator_readable_size: size_t = 0;
    let mut current_block: u64;
    if bc_is_zero(divisor) {
        return false_0 != 0;
    }
    _bc_free_num_ex(quot, 0 as ::core::ffi::c_int != 0);
    let mut quot_scale: size_t = scale;
    if !bc_is_zero(numerator) {
        if _bc_do_compare(
            divisor,
            bcmath_globals._one_,
            (*divisor).n_scale,
            false_0 != 0,
        ) as ::core::ffi::c_int == BCMATH_EQUAL as ::core::ffi::c_int
        {
            bc_divide_by_one(numerator, quot, quot_scale);
            if bc_is_zero(*quot) {
                (**quot).n_sign = PLUS;
            } else {
                (**quot).n_sign = (if (*numerator).n_sign as ::core::ffi::c_uint
                    == (*divisor).n_sign as ::core::ffi::c_uint
                {
                    PLUS as ::core::ffi::c_int
                } else {
                    MINUS as ::core::ffi::c_int
                }) as sign;
            }
            return true_0 != 0;
        }
        numeratorptr = (*numerator).n_value;
        numerator_size = (*numerator)
            .n_len
            .wrapping_add(quot_scale)
            .wrapping_add((*divisor).n_scale);
        divisorptr = (*divisor).n_value;
        divisor_size = (*divisor).n_len.wrapping_add((*divisor).n_scale);
        numerator_leading_zeros = 0 as size_t;
        loop {
            if !(php_zend_type_core::value_is_zero(*numeratorptr as ::core::ffi::c_int)) {
                current_block = 15976848397966268834;
                break;
            }
            numeratorptr = numeratorptr.offset(1);
            numerator_leading_zeros = numerator_leading_zeros.wrapping_add(1);
            if numerator_leading_zeros == numerator_size {
                current_block = 12397897257543349221;
                break;
            }
        }
        match current_block {
            12397897257543349221 => {}
            _ => {
                numerator_size = numerator_size.wrapping_sub(numerator_leading_zeros);
                while php_zend_type_core::value_is_zero(*divisorptr as ::core::ffi::c_int) {
                    divisorptr = divisorptr.offset(1);
                    divisor_size = divisor_size.wrapping_sub(1);
                }
                if !(divisor_size > numerator_size) {
                    divisor_trailing_zeros = 0 as size_t;
                    let mut i: size_t = divisor_size.wrapping_sub(1 as size_t);
                    while php_zend_type_core::value_is_positive(i) {
                        if *divisorptr.offset(i as isize) as ::core::ffi::c_int
                            != 0 as ::core::ffi::c_int
                        {
                            break;
                        }
                        divisor_trailing_zeros = divisor_trailing_zeros.wrapping_add(1);
                        i = i.wrapping_sub(1);
                    }
                    divisor_size = divisor_size.wrapping_sub(divisor_trailing_zeros);
                    numerator_size = numerator_size.wrapping_sub(divisor_trailing_zeros);
                    quot_size = numerator_size
                        .wrapping_sub(divisor_size)
                        .wrapping_add(1 as size_t);
                    if quot_size > quot_scale {
                        *quot = _bc_new_num_nonzeroed_ex(
                            quot_size.wrapping_sub(quot_scale),
                            quot_scale,
                            0 as ::core::ffi::c_int != 0,
                        );
                    } else {
                        *quot = _bc_new_num_nonzeroed_ex(
                            1 as size_t,
                            quot_scale,
                            0 as ::core::ffi::c_int != 0,
                        );
                    }
                    numerator_readable_size = (*numerator)
                        .n_len
                        .wrapping_add((*numerator).n_scale)
                        .wrapping_sub(numerator_leading_zeros);
                    if php_zend_type_core::value_is_one(divisor_size)
                        && php_zend_type_core::value_is_one(*divisorptr as ::core::ffi::c_int)
                    {
                        bc_divide_by_pow_10(
                            numeratorptr,
                            numerator_readable_size,
                            quot,
                            quot_size,
                            quot_scale,
                        );
                        if bc_is_zero(*quot) {
                            (**quot).n_sign = PLUS;
                        } else {
                            (**quot).n_sign = (if (*numerator).n_sign
                                as ::core::ffi::c_uint
                                == (*divisor).n_sign as ::core::ffi::c_uint
                            {
                                PLUS as ::core::ffi::c_int
                            } else {
                                MINUS as ::core::ffi::c_int
                            }) as sign;
                        }
                        return true_0 != 0;
                    }
                    bc_do_div(
                        numeratorptr,
                        numerator_size,
                        numerator_readable_size,
                        divisorptr,
                        divisor_size,
                        quot,
                        quot_size,
                    );
                    _bc_rm_leading_zeros(*quot);
                    if bc_is_zero(*quot) {
                        (**quot).n_sign = PLUS;
                        (**quot).n_scale = 0 as size_t;
                    } else {
                        (**quot).n_sign = (if (*numerator).n_sign as ::core::ffi::c_uint
                            == (*divisor).n_sign as ::core::ffi::c_uint
                        {
                            PLUS as ::core::ffi::c_int
                        } else {
                            MINUS as ::core::ffi::c_int
                        }) as sign;
                    }
                    return true_0 != 0;
                }
            }
        }
    }
    *quot = bc_copy_num(bcmath_globals._zero_);
    return true_0 != 0;
}
pub const BC_VECTOR_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const BC_VECTOR_BOUNDARY_NUM: BC_VECTOR = 100000000 as ::core::ffi::c_int
    as BC_VECTOR;
pub const BC_STACK_VECTOR_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
static mut BC_POW_10_LUT: [BC_VECTOR; 9] = [
    1 as ::core::ffi::c_int as BC_VECTOR,
    10 as ::core::ffi::c_int as BC_VECTOR,
    100 as ::core::ffi::c_int as BC_VECTOR,
    1000 as ::core::ffi::c_int as BC_VECTOR,
    10000 as ::core::ffi::c_int as BC_VECTOR,
    100000 as ::core::ffi::c_int as BC_VECTOR,
    1000000 as ::core::ffi::c_int as BC_VECTOR,
    10000000 as ::core::ffi::c_int as BC_VECTOR,
    100000000 as ::core::ffi::c_int as BC_VECTOR,
];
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
unsafe extern "C" fn bc_convert_to_vector_with_zero_pad(
    mut n_vector: *mut BC_VECTOR,
    mut nend: *const ::core::ffi::c_char,
    mut nlen: size_t,
    mut zeros: size_t,
) {
    while zeros >= BC_VECTOR_SIZE as size_t {
        *n_vector = 0 as BC_VECTOR;
        n_vector = n_vector.offset(1);
        zeros = zeros.wrapping_sub(BC_VECTOR_SIZE as size_t);
    }
    if php_zend_type_core::value_is_positive(zeros) {
        *n_vector = 0 as BC_VECTOR;
        let mut digit_base_value: BC_VECTOR = BC_POW_10_LUT[zeros as usize];
        let mut len_to_write: size_t = if (8 as size_t).wrapping_sub(zeros) > nlen {
            nlen
        } else {
            (8 as size_t).wrapping_sub(zeros)
        };
        let mut i: size_t = 0 as size_t;
        while i < len_to_write {
            *n_vector = (*n_vector)
                .wrapping_add((*nend as BC_VECTOR).wrapping_mul(digit_base_value));
            digit_base_value = digit_base_value.wrapping_mul(BASE as BC_VECTOR);
            nend = nend.offset(-1);
            i = i.wrapping_add(1);
        }
        n_vector = n_vector.offset(1);
        nlen = nlen.wrapping_sub(len_to_write);
    }
    if php_zend_type_core::value_is_zero(nlen) {
        return;
    }
    bc_convert_to_vector(n_vector, nend, nlen);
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
