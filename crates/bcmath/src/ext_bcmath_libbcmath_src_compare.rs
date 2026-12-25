extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn bc_is_zero_for_scale(num: bc_num, scale: size_t) -> bool;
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
pub type __uint64_t = u64;
pub type uint64_t = __uint64_t;
pub type bcmath_compare_result = ::core::ffi::c_int;
pub const BCMATH_RIGHT_GREATER: bcmath_compare_result = -1;
pub const BCMATH_LEFT_GREATER: bcmath_compare_result = 1;
pub const BCMATH_EQUAL: bcmath_compare_result = 0;
pub type BC_VECTOR = uint64_t;
#[inline]
unsafe extern "C" fn bc_compare_get_result_val(
    mut left_abs_greater: bool,
    mut use_sign: bool,
    mut left_sign: sign,
) -> bcmath_compare_result {
    if left_abs_greater {
        if !use_sign
            || left_sign as ::core::ffi::c_uint
                == PLUS as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return BCMATH_LEFT_GREATER
        } else {
            return BCMATH_RIGHT_GREATER
        }
    } else if !use_sign
        || left_sign as ::core::ffi::c_uint
            == PLUS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return BCMATH_RIGHT_GREATER
    } else {
        return BCMATH_LEFT_GREATER
    };
}
#[no_mangle]
pub unsafe extern "C" fn _bc_do_compare(
    mut n1: bc_num,
    mut n2: bc_num,
    mut scale: size_t,
    mut use_sign: bool,
) -> bcmath_compare_result {
    if php_zend_type_core::value_is_nonzero(use_sign as ::core::ffi::c_int)
        && (*n1).n_sign as ::core::ffi::c_uint != (*n2).n_sign as ::core::ffi::c_uint
    {
        if ((*n1).n_scale > scale || (*n2).n_scale > scale) && php_zend_type_core::value_is_one((*n1).n_len)
            && php_zend_type_core::value_is_one((*n2).n_len)
            && *(*n1).n_value.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            && *(*n2).n_value.offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            && php_zend_type_core::value_is_nonzero(bc_is_zero_for_scale(n1, scale) as ::core::ffi::c_int)
            && php_zend_type_core::value_is_nonzero(bc_is_zero_for_scale(n2, scale) as ::core::ffi::c_int)
        {
            return BCMATH_EQUAL;
        }
        if (*n1).n_sign as ::core::ffi::c_uint
            == PLUS as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return BCMATH_LEFT_GREATER
        } else {
            return BCMATH_RIGHT_GREATER
        }
    }
    if (*n1).n_len != (*n2).n_len {
        return bc_compare_get_result_val(
            (*n1).n_len > (*n2).n_len,
            use_sign,
            (*n1).n_sign,
        );
    }
    let mut n1_scale: size_t = if (*n1).n_scale > scale { scale } else { (*n1).n_scale };
    let mut n2_scale: size_t = if (*n2).n_scale > scale { scale } else { (*n2).n_scale };
    let mut count: size_t = (*n1)
        .n_len
        .wrapping_add((if n1_scale > n2_scale { n2_scale } else { n1_scale }));
    let mut n1ptr: *const ::core::ffi::c_char = (*n1).n_value;
    let mut n2ptr: *const ::core::ffi::c_char = (*n2).n_value;
    while count >= ::core::mem::size_of::<BC_VECTOR>() as usize {
        let mut n1bytes: BC_VECTOR = 0;
        let mut n2bytes: BC_VECTOR = 0;
        memcpy(
            &raw mut n1bytes as *mut ::core::ffi::c_void,
            n1ptr as *const ::core::ffi::c_void,
            ::core::mem::size_of::<BC_VECTOR>() as size_t,
        );
        memcpy(
            &raw mut n2bytes as *mut ::core::ffi::c_void,
            n2ptr as *const ::core::ffi::c_void,
            ::core::mem::size_of::<BC_VECTOR>() as size_t,
        );
        if n1bytes != n2bytes {
            n1bytes = n1bytes.swap_bytes() as BC_VECTOR;
            n2bytes = n2bytes.swap_bytes() as BC_VECTOR;
            return bc_compare_get_result_val(n1bytes > n2bytes, use_sign, (*n1).n_sign);
        }
        count = (count as ::core::ffi::c_ulong)
            .wrapping_sub(
                ::core::mem::size_of::<BC_VECTOR>() as usize as ::core::ffi::c_ulong,
            ) as size_t as size_t;
        n1ptr = n1ptr.offset(::core::mem::size_of::<BC_VECTOR>() as usize as isize);
        n2ptr = n2ptr.offset(::core::mem::size_of::<BC_VECTOR>() as usize as isize);
    }
    while php_zend_type_core::value_is_positive(count)
        && *n1ptr as ::core::ffi::c_int == *n2ptr as ::core::ffi::c_int
    {
        n1ptr = n1ptr.offset(1);
        n2ptr = n2ptr.offset(1);
        count = count.wrapping_sub(1);
    }
    if php_zend_type_core::value_is_nonzero(count) {
        return bc_compare_get_result_val(
            *n1ptr as ::core::ffi::c_int > *n2ptr as ::core::ffi::c_int,
            use_sign,
            (*n1).n_sign,
        );
    }
    if n1_scale != n2_scale {
        if n1_scale > n2_scale {
            count = n1_scale.wrapping_sub(n2_scale);
            while php_zend_type_core::value_is_positive(count) {
                let fresh0 = n1ptr;
                n1ptr = n1ptr.offset(1);
                if php_zend_type_core::value_is_nonzero(*fresh0 as ::core::ffi::c_int) {
                    if !use_sign
                        || (*n1).n_sign as ::core::ffi::c_uint
                            == PLUS as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        return BCMATH_LEFT_GREATER
                    } else {
                        return BCMATH_RIGHT_GREATER
                    }
                }
                count = count.wrapping_sub(1);
            }
        } else {
            count = n2_scale.wrapping_sub(n1_scale);
            while php_zend_type_core::value_is_positive(count) {
                let fresh1 = n2ptr;
                n2ptr = n2ptr.offset(1);
                if php_zend_type_core::value_is_nonzero(*fresh1 as ::core::ffi::c_int) {
                    if !use_sign
                        || (*n1).n_sign as ::core::ffi::c_uint
                            == PLUS as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        return BCMATH_RIGHT_GREATER
                    } else {
                        return BCMATH_LEFT_GREATER
                    }
                }
                count = count.wrapping_sub(1);
            }
        }
    }
    return BCMATH_EQUAL;
}
#[no_mangle]
pub unsafe extern "C" fn bc_compare(
    mut n1: bc_num,
    mut n2: bc_num,
    mut scale: size_t,
) -> bcmath_compare_result {
    return _bc_do_compare(n1, n2, scale, true_0 != 0);
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
