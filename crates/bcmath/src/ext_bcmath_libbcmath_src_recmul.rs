extern "C" {
    fn _safe_emalloc(
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _efree(ptr: *mut ::core::ffi::c_void);
    fn _bc_rm_leading_zeros(num: bc_num);
    fn bc_write_bcd_representation(value: uint32_t, str: *mut ::core::ffi::c_char);
    fn bc_parse_chunk_chars(str: *const ::core::ffi::c_char) -> BC_VECTOR;
    fn _bc_new_num_nonzeroed_ex(
        length: size_t,
        scale: size_t,
        persistent: bool,
    ) -> bc_num;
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
pub type BC_VECTOR = uint64_t;
#[inline]
unsafe extern "C" fn bc_mul_carry_calc(
    mut prod_vector: *mut BC_VECTOR,
    mut prod_arr_size: size_t,
) {
    let mut i: size_t = 0 as size_t;
    while i < prod_arr_size.wrapping_sub(1 as size_t) {
        let ref mut fresh2 = *prod_vector.offset(i.wrapping_add(1 as size_t) as isize);
        *fresh2 = (*fresh2)
            .wrapping_add(
                (*prod_vector.offset(i as isize)).wrapping_div(BC_VECTOR_BOUNDARY_NUM),
            );
        let ref mut fresh3 = *prod_vector.offset(i as isize);
        *fresh3 = (*fresh3).wrapping_rem(BC_VECTOR_BOUNDARY_NUM);
        i = i.wrapping_add(1);
    }
}
#[inline]
unsafe extern "C" fn bc_fast_mul(
    mut n1: bc_num,
    mut n1len: size_t,
    mut n2: bc_num,
    mut n2len: size_t,
    mut prod: *mut bc_num,
) {
    let mut n1end: *const ::core::ffi::c_char = (*n1)
        .n_value
        .offset(n1len as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    let mut n2end: *const ::core::ffi::c_char = (*n2)
        .n_value
        .offset(n2len as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    let mut n1_vector: BC_VECTOR = bc_partial_convert_to_vector(n1end, n1len);
    let mut n2_vector: BC_VECTOR = bc_partial_convert_to_vector(n2end, n2len);
    let mut prod_vector: BC_VECTOR = n1_vector.wrapping_mul(n2_vector);
    let mut prodlen: size_t = n1len.wrapping_add(n2len);
    *prod = _bc_new_num_nonzeroed_ex(prodlen, 0 as size_t, 0 as ::core::ffi::c_int != 0);
    let mut pptr: *mut ::core::ffi::c_char = (**prod).n_value;
    let mut pend: *mut ::core::ffi::c_char = pptr
        .offset(prodlen as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    while pend >= pptr {
        let fresh4 = pend;
        pend = pend.offset(-1);
        *fresh4 = prod_vector.wrapping_rem(BASE as BC_VECTOR) as ::core::ffi::c_char;
        prod_vector = prod_vector.wrapping_div(BASE as BC_VECTOR);
    }
}
#[inline]
unsafe extern "C" fn bc_standard_vector_mul(
    mut n1_vector: *const BC_VECTOR,
    mut n1_arr_size: size_t,
    mut n2_vector: *const BC_VECTOR,
    mut n2_arr_size: size_t,
    mut prod_vector: *mut BC_VECTOR,
    mut prod_arr_size: size_t,
) {
    let mut i: size_t = 0 as size_t;
    while i < prod_arr_size {
        *prod_vector.offset(i as isize) = 0 as BC_VECTOR;
        i = i.wrapping_add(1);
    }
    let mut count: size_t = 0 as size_t;
    let mut i_0: size_t = 0 as size_t;
    while i_0 < n1_arr_size {
        if (count
            >= (!(0 as ::core::ffi::c_int as size_t))
                .wrapping_div(
                    (100000000 as ::core::ffi::c_int as size_t)
                        .wrapping_mul(100000000 as ::core::ffi::c_int as size_t),
                )) as ::core::ffi::c_int as ::core::ffi::c_long != 0
        {
            bc_mul_carry_calc(prod_vector, prod_arr_size);
            count = 0 as size_t;
        }
        count = count.wrapping_add(1);
        let mut j: size_t = 0 as size_t;
        while j < n2_arr_size {
            let ref mut fresh1 = *prod_vector.offset(i_0.wrapping_add(j) as isize);
            *fresh1 = (*fresh1)
                .wrapping_add(
                    (*n1_vector.offset(i_0 as isize))
                        .wrapping_mul(*n2_vector.offset(j as isize)),
                );
            j = j.wrapping_add(1);
        }
        i_0 = i_0.wrapping_add(1);
    }
    bc_mul_carry_calc(prod_vector, prod_arr_size);
}
unsafe extern "C" fn bc_standard_mul(
    mut n1: bc_num,
    mut n1len: size_t,
    mut n2: bc_num,
    mut n2len: size_t,
    mut prod: *mut bc_num,
) {
    let mut n1end: *const ::core::ffi::c_char = (*n1)
        .n_value
        .offset(n1len as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    let mut n2end: *const ::core::ffi::c_char = (*n2)
        .n_value
        .offset(n2len as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    let mut prodlen: size_t = n1len.wrapping_add(n2len);
    let mut n1_arr_size: size_t = n1len
        .wrapping_add(BC_VECTOR_SIZE as size_t)
        .wrapping_sub(1 as size_t)
        .wrapping_div(BC_VECTOR_SIZE as size_t);
    let mut n2_arr_size: size_t = n2len
        .wrapping_add(BC_VECTOR_SIZE as size_t)
        .wrapping_sub(1 as size_t)
        .wrapping_div(BC_VECTOR_SIZE as size_t);
    let mut prod_arr_size: size_t = prodlen
        .wrapping_add(BC_VECTOR_SIZE as size_t)
        .wrapping_sub(1 as size_t)
        .wrapping_div(BC_VECTOR_SIZE as size_t);
    let mut stack_vectors: [BC_VECTOR; 8] = [0; 8];
    let mut allocation_arr_size: size_t = n1_arr_size
        .wrapping_add(n2_arr_size)
        .wrapping_add(prod_arr_size);
    let mut n1_vector: *mut BC_VECTOR = ::core::ptr::null_mut::<BC_VECTOR>();
    if allocation_arr_size <= BC_STACK_VECTOR_SIZE as size_t {
        n1_vector = &raw mut stack_vectors as *mut BC_VECTOR;
    } else {
        n1_vector = _safe_emalloc(
            allocation_arr_size,
            ::core::mem::size_of::<BC_VECTOR>() as size_t,
            0 as size_t,
        ) as *mut BC_VECTOR;
    }
    let mut n2_vector: *mut BC_VECTOR = n1_vector.offset(n1_arr_size as isize);
    let mut prod_vector: *mut BC_VECTOR = n2_vector.offset(n2_arr_size as isize);
    bc_convert_to_vector(n1_vector, n1end, n1len);
    bc_convert_to_vector(n2_vector, n2end, n2len);
    bc_standard_vector_mul(
        n1_vector,
        n1_arr_size,
        n2_vector,
        n2_arr_size,
        prod_vector,
        prod_arr_size,
    );
    *prod = _bc_new_num_nonzeroed_ex(prodlen, 0 as size_t, 0 as ::core::ffi::c_int != 0);
    let mut pptr: *mut ::core::ffi::c_char = (**prod).n_value;
    let mut pend: *mut ::core::ffi::c_char = pptr
        .offset(prodlen as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    bc_convert_vector_to_char(prod_vector, pptr, pend, prod_arr_size);
    if allocation_arr_size > BC_STACK_VECTOR_SIZE as size_t {
        _efree(n1_vector as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn bc_multiply(
    mut n1: bc_num,
    mut n2: bc_num,
    mut scale: size_t,
) -> bc_num {
    let mut prod: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut len1: size_t = (*n1).n_len.wrapping_add((*n1).n_scale);
    let mut len2: size_t = (*n2).n_len.wrapping_add((*n2).n_scale);
    let mut full_scale: size_t = (*n1).n_scale.wrapping_add((*n2).n_scale);
    let mut prod_scale: size_t = if full_scale
        > (if scale
            > (if (*n1).n_scale > (*n2).n_scale { (*n1).n_scale } else { (*n2).n_scale })
        {
            scale
        } else {
            (if (*n1).n_scale > (*n2).n_scale { (*n1).n_scale } else { (*n2).n_scale })
        })
    {
        if scale
            > (if (*n1).n_scale > (*n2).n_scale { (*n1).n_scale } else { (*n2).n_scale })
        {
            scale
        } else if (*n1).n_scale > (*n2).n_scale {
            (*n1).n_scale
        } else {
            (*n2).n_scale
        }
    } else {
        full_scale
    };
    if len1 <= BC_VECTOR_SIZE as size_t && len2 <= BC_VECTOR_SIZE as size_t {
        bc_fast_mul(n1, len1, n2, len2, &raw mut prod);
    } else {
        bc_standard_mul(n1, len1, n2, len2, &raw mut prod);
    }
    (*prod).n_sign = (if (*n1).n_sign as ::core::ffi::c_uint
        == (*n2).n_sign as ::core::ffi::c_uint
    {
        PLUS as ::core::ffi::c_int
    } else {
        MINUS as ::core::ffi::c_int
    }) as sign;
    (*prod).n_len = (*prod).n_len.wrapping_sub(full_scale);
    (*prod).n_scale = prod_scale;
    _bc_rm_leading_zeros(prod);
    if bc_is_zero(prod) {
        (*prod).n_sign = PLUS;
        (*prod).n_scale = 0 as size_t;
    }
    return prod;
}
#[no_mangle]
pub unsafe extern "C" fn bc_multiply_vector(
    mut n1_vector: *const BC_VECTOR,
    mut n1_arr_size: size_t,
    mut n2_vector: *const BC_VECTOR,
    mut n2_arr_size: size_t,
    mut prod_vector: *mut BC_VECTOR,
    mut prod_arr_size: size_t,
) {
    if php_zend_type_core::value_is_one(n1_arr_size) && php_zend_type_core::value_is_one(n2_arr_size) {
        *prod_vector.offset(0 as ::core::ffi::c_int as isize) = (*n1_vector)
            .wrapping_mul(*n2_vector);
        if prod_arr_size == 2 as size_t {
            *prod_vector.offset(1 as ::core::ffi::c_int as isize) = (*prod_vector
                .offset(0 as ::core::ffi::c_int as isize))
                .wrapping_div(BC_VECTOR_BOUNDARY_NUM);
            let ref mut fresh5 = *prod_vector.offset(0 as ::core::ffi::c_int as isize);
            *fresh5 = (*fresh5).wrapping_rem(BC_VECTOR_BOUNDARY_NUM);
        }
    } else {
        bc_standard_vector_mul(
            n1_vector,
            n1_arr_size,
            n2_vector,
            n2_arr_size,
            prod_vector,
            prod_arr_size,
        );
    };
}
pub const BC_VECTOR_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const BC_VECTOR_BOUNDARY_NUM: BC_VECTOR = 100000000 as ::core::ffi::c_int
    as BC_VECTOR;
pub const BC_STACK_VECTOR_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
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
pub const BASE: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
