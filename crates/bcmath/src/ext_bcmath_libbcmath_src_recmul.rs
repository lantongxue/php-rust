use php_zend_core::zend_alloc::_efree;
use crate::ext_bcmath_libbcmath_src_init::_bc_new_num_nonzeroed_ex;
use php_zend_helpers::alloc::{_safe_emalloc};
use crate::ext_bcmath_libbcmath_src_rmzero::_bc_rm_leading_zeros;
use crate::ext_bcmath_libbcmath_src_zero::bc_is_zero;

pub type size_t = usize;
pub type sign = ::core::ffi::c_uint;
pub const MINUS: sign = 1;
pub const PLUS: sign = 0;
pub type bc_struct = php_zend_layout::BcStruct<sign>;
pub type bc_num = *mut bc_struct;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type BC_VECTOR = uint64_t;
#[inline]
fn bc_mul_carry_calc(
    mut prod_vector: *mut BC_VECTOR,
    mut prod_arr_size: size_t,
) {
    unsafe {
    let mut i: size_t = 0 as size_t;
    while i < prod_arr_size.wrapping_sub(1 as size_t) {
        let ref mut fresh2 = *prod_vector.wrapping_offset(i.wrapping_add(1 as size_t) as isize);
        *fresh2 = (*fresh2)
            .wrapping_add(
                (*prod_vector.wrapping_offset(i as isize)).wrapping_div(BC_VECTOR_BOUNDARY_NUM),
            );
        let ref mut fresh3 = *prod_vector.wrapping_offset(i as isize);
        *fresh3 = (*fresh3).wrapping_rem(BC_VECTOR_BOUNDARY_NUM);
        i = i.wrapping_add(1);
    }
    }
}
#[inline]
fn bc_fast_mul(
    mut n1: bc_num,
    mut n1len: size_t,
    mut n2: bc_num,
    mut n2len: size_t,
    mut prod: *mut bc_num,
) {
    unsafe {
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
    *prod = _bc_new_num_nonzeroed_ex(prodlen, 0 as size_t, false);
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
}
#[inline]
fn bc_standard_vector_mul(
    mut n1_vector: *const BC_VECTOR,
    mut n1_arr_size: size_t,
    mut n2_vector: *const BC_VECTOR,
    mut n2_arr_size: size_t,
    mut prod_vector: *mut BC_VECTOR,
    mut prod_arr_size: size_t,
) {
    unsafe {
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
                ))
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
}
fn bc_standard_mul(
    mut n1: bc_num,
    mut n1len: size_t,
    mut n2: bc_num,
    mut n2len: size_t,
    mut prod: *mut bc_num,
) {
    unsafe {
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
    *prod = _bc_new_num_nonzeroed_ex(prodlen, 0 as size_t, false);
    let mut pptr: *mut ::core::ffi::c_char = (**prod).n_value;
    let mut pend: *mut ::core::ffi::c_char = pptr
        .offset(prodlen as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    bc_convert_vector_to_char(prod_vector, pptr, pend, prod_arr_size);
    if allocation_arr_size > BC_STACK_VECTOR_SIZE as size_t {
        _efree(n1_vector as *mut ::core::ffi::c_void);
    }
    }
}
pub fn bc_multiply(
    mut n1: bc_num,
    mut n2: bc_num,
    mut scale: size_t,
) -> bc_num {
    let mut prod: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut len1: size_t = php_zend_helpers::ptr_mut(n1).n_len.wrapping_add(php_zend_helpers::ptr_mut(n1).n_scale);
    let mut len2: size_t = php_zend_helpers::ptr_mut(n2).n_len.wrapping_add(php_zend_helpers::ptr_mut(n2).n_scale);
    let mut full_scale: size_t = php_zend_helpers::ptr_mut(n1).n_scale.wrapping_add(php_zend_helpers::ptr_mut(n2).n_scale);
    let mut prod_scale: size_t = if full_scale
        > (if scale
            > (if php_zend_helpers::ptr_mut(n1).n_scale > php_zend_helpers::ptr_mut(n2).n_scale { php_zend_helpers::ptr_mut(n1).n_scale } else { php_zend_helpers::ptr_mut(n2).n_scale })
        {
            scale
        } else {
            (if php_zend_helpers::ptr_mut(n1).n_scale > php_zend_helpers::ptr_mut(n2).n_scale { (php_zend_helpers::ptr_read(n1)).n_scale } else { (php_zend_helpers::ptr_read(n2)).n_scale })
        })
    {
        if scale
            > (if (php_zend_helpers::ptr_read(n1)).n_scale > (php_zend_helpers::ptr_read(n2)).n_scale { (php_zend_helpers::ptr_read(n1)).n_scale } else { (php_zend_helpers::ptr_read(n2)).n_scale })
        {
            scale
        } else if (php_zend_helpers::ptr_read(n1)).n_scale > (php_zend_helpers::ptr_read(n2)).n_scale {
            (php_zend_helpers::ptr_read(n1)).n_scale
        } else {
            (php_zend_helpers::ptr_read(n2)).n_scale
        }
    } else {
        full_scale
    };
    if len1 <= BC_VECTOR_SIZE as size_t && len2 <= BC_VECTOR_SIZE as size_t {
        bc_fast_mul(n1, len1, n2, len2, &raw mut prod);
    } else {
        bc_standard_mul(n1, len1, n2, len2, &raw mut prod);
    }
    (php_zend_helpers::ptr_read(prod)).n_sign = (if (php_zend_helpers::ptr_read(n1)).n_sign as ::core::ffi::c_uint
        == (php_zend_helpers::ptr_read(n2)).n_sign as ::core::ffi::c_uint
    {
        PLUS as ::core::ffi::c_int
    } else {
        MINUS as ::core::ffi::c_int
    }) as sign;
    (php_zend_helpers::ptr_read(prod)).n_len = (php_zend_helpers::ptr_read(prod)).n_len.wrapping_sub(full_scale);
    (php_zend_helpers::ptr_read(prod)).n_scale = prod_scale;
    _bc_rm_leading_zeros(prod);
    if bc_is_zero(prod) {
        (php_zend_helpers::ptr_read(prod)).n_sign = PLUS;
        (php_zend_helpers::ptr_read(prod)).n_scale = 0 as size_t;
    }
    return prod;
    }
pub fn bc_multiply_vector(
    mut n1_vector: *const BC_VECTOR,
    mut n1_arr_size: size_t,
    mut n2_vector: *const BC_VECTOR,
    mut n2_arr_size: size_t,
    mut prod_vector: *mut BC_VECTOR,
    mut prod_arr_size: size_t,
) {
    unsafe {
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
}
pub const BC_VECTOR_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const BC_VECTOR_BOUNDARY_NUM: BC_VECTOR = 100000000 as ::core::ffi::c_int
    as BC_VECTOR;
pub const BC_STACK_VECTOR_SIZE: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
use php_zend_helpers::bc_partial_convert_to_vector;

use php_zend_helpers::bc_convert_to_vector;

use php_zend_helpers::bc_convert_vector_to_char;

pub const BASE: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
