extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _bc_rm_leading_zeros(num: bc_num);
    fn _bc_new_num_nonzeroed_ex(
        length: size_t,
        scale: size_t,
        persistent: bool,
    ) -> bc_num;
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
pub type BC_VECTOR = uint64_t;
pub const SWAR_ONES: size_t = (!(0 as ::core::ffi::c_int as size_t))
    .wrapping_div(0xff as size_t);
#[no_mangle]
pub unsafe extern "C" fn _bc_do_add(mut n1: bc_num, mut n2: bc_num) -> bc_num {
    let mut sum: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut sum_len: size_t = (if (*n1).n_len > (*n2).n_len {
        (*n1).n_len
    } else {
        (*n2).n_len
    })
        .wrapping_add(1 as size_t);
    let mut sum_scale: size_t = if (*n1).n_scale > (*n2).n_scale {
        (*n1).n_scale
    } else {
        (*n2).n_scale
    };
    let mut min_len: size_t = if (*n1).n_len > (*n2).n_len {
        (*n2).n_len
    } else {
        (*n1).n_len
    };
    let mut min_scale: size_t = if (*n1).n_scale > (*n2).n_scale {
        (*n2).n_scale
    } else {
        (*n1).n_scale
    };
    let mut min_bytes: size_t = min_len.wrapping_add(min_scale);
    let mut sumptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut carry: bool = 0 as ::core::ffi::c_int != 0;
    let mut count: size_t = 0;
    sum = _bc_new_num_nonzeroed_ex(sum_len, sum_scale, 0 as ::core::ffi::c_int != 0);
    let mut n1ptr: *const ::core::ffi::c_char = (*n1)
        .n_value
        .offset((*n1).n_len as isize)
        .offset((*n1).n_scale as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    let mut n2ptr: *const ::core::ffi::c_char = (*n2)
        .n_value
        .offset((*n2).n_len as isize)
        .offset((*n2).n_scale as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    sumptr = (*sum)
        .n_value
        .offset(sum_scale as isize)
        .offset(sum_len as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    if (*n1).n_scale != min_scale {
        count = (*n1).n_scale.wrapping_sub(min_scale);
        while php_zend_type_core::value_is_positive(count) {
            let fresh0 = n1ptr;
            n1ptr = n1ptr.offset(-1);
            let fresh1 = sumptr;
            sumptr = sumptr.offset(-1);
            *fresh1 = *fresh0;
            count = count.wrapping_sub(1);
        }
    } else {
        count = (*n2).n_scale.wrapping_sub(min_scale);
        while php_zend_type_core::value_is_positive(count) {
            let fresh2 = n2ptr;
            n2ptr = n2ptr.offset(-1);
            let fresh3 = sumptr;
            sumptr = sumptr.offset(-1);
            *fresh3 = *fresh2;
            count = count.wrapping_sub(1);
        }
    }
    count = 0 as size_t;
    if min_bytes >= ::core::mem::size_of::<BC_VECTOR>() as usize {
        sumptr = sumptr.offset(1);
        n1ptr = n1ptr.offset(1);
        n2ptr = n2ptr.offset(1);
        while count.wrapping_add(::core::mem::size_of::<BC_VECTOR>() as size_t)
            <= min_bytes
        {
            sumptr = sumptr
                .offset(-(::core::mem::size_of::<BC_VECTOR>() as usize as isize));
            n1ptr = n1ptr
                .offset(-(::core::mem::size_of::<BC_VECTOR>() as usize as isize));
            n2ptr = n2ptr
                .offset(-(::core::mem::size_of::<BC_VECTOR>() as usize as isize));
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
            n1bytes = n1bytes.swap_bytes() as BC_VECTOR;
            n2bytes = n2bytes.swap_bytes() as BC_VECTOR;
            n1bytes = (n1bytes as ::core::ffi::c_ulong)
                .wrapping_add(
                    SWAR_ONES
                        .wrapping_mul(0xf6 as size_t)
                        .wrapping_add(n2bytes as size_t)
                        .wrapping_add(carry as size_t) as ::core::ffi::c_ulong,
                ) as BC_VECTOR as BC_VECTOR;
            carry = n1bytes
                & (1 as ::core::ffi::c_int as BC_VECTOR)
                    << (8 as usize)
                        .wrapping_mul(::core::mem::size_of::<BC_VECTOR>() as usize)
                        .wrapping_sub(1 as usize) == 0;
            let mut sum_mask: BC_VECTOR = ((n1bytes
                & (SWAR_ONES as BC_VECTOR).wrapping_mul(0x80 as BC_VECTOR))
                >> 7 as ::core::ffi::c_int)
                .wrapping_mul(0xf6 as BC_VECTOR);
            n1bytes = n1bytes.wrapping_sub(sum_mask);
            n1bytes = n1bytes.swap_bytes() as BC_VECTOR;
            memcpy(
                sumptr as *mut ::core::ffi::c_void,
                &raw mut n1bytes as *const ::core::ffi::c_void,
                ::core::mem::size_of::<BC_VECTOR>() as size_t,
            );
            count = (count as ::core::ffi::c_ulong)
                .wrapping_add(
                    ::core::mem::size_of::<BC_VECTOR>() as usize as ::core::ffi::c_ulong,
                ) as size_t as size_t;
        }
        sumptr = sumptr.offset(-1);
        n1ptr = n1ptr.offset(-1);
        n2ptr = n2ptr.offset(-1);
    }
    while count < min_bytes {
        let fresh4 = n1ptr;
        n1ptr = n1ptr.offset(-1);
        let fresh5 = n2ptr;
        n2ptr = n2ptr.offset(-1);
        *sumptr = (*fresh4 as ::core::ffi::c_int + *fresh5 as ::core::ffi::c_int
            + carry as ::core::ffi::c_int) as ::core::ffi::c_char;
        if *sumptr as ::core::ffi::c_int >= BASE {
            *sumptr = (*sumptr as ::core::ffi::c_int - BASE) as ::core::ffi::c_char;
            carry = 1 as ::core::ffi::c_int != 0;
        } else {
            carry = 0 as ::core::ffi::c_int != 0;
        }
        sumptr = sumptr.offset(-1);
        count = count.wrapping_add(1);
    }
    if (*n1).n_len != (*n2).n_len {
        if (*n2).n_len > (*n1).n_len {
            n1ptr = n2ptr;
        }
        count = sum_len.wrapping_sub(min_len);
        while count > 1 as size_t {
            let fresh6 = n1ptr;
            n1ptr = n1ptr.offset(-1);
            *sumptr = (*fresh6 as ::core::ffi::c_int + carry as ::core::ffi::c_int)
                as ::core::ffi::c_char;
            if *sumptr as ::core::ffi::c_int >= BASE {
                *sumptr = (*sumptr as ::core::ffi::c_int - BASE) as ::core::ffi::c_char;
                carry = 1 as ::core::ffi::c_int != 0;
            } else {
                carry = 0 as ::core::ffi::c_int != 0;
            }
            sumptr = sumptr.offset(-1);
            count = count.wrapping_sub(1);
        }
    }
    *sumptr = carry as ::core::ffi::c_char;
    _bc_rm_leading_zeros(sum);
    return sum;
}
#[no_mangle]
pub unsafe extern "C" fn _bc_do_sub(mut n1: bc_num, mut n2: bc_num) -> bc_num {
    let mut diff: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut diff_len: size_t = if ((*n1).n_len >= (*n2).n_len) as ::core::ffi::c_int
        as ::core::ffi::c_long != 0
    {
        (*n1).n_len
    } else {
        (*n2).n_len
    };
    let mut diff_scale: size_t = if (*n1).n_scale > (*n2).n_scale {
        (*n1).n_scale
    } else {
        (*n2).n_scale
    };
    let mut min_len: size_t = if (*n1).n_len >= (*n2).n_len {
        (*n2).n_len
    } else {
        (*n1).n_len
    };
    let mut min_scale: size_t = if (*n1).n_scale > (*n2).n_scale {
        (*n2).n_scale
    } else {
        (*n1).n_scale
    };
    let mut min_bytes: size_t = min_len.wrapping_add(min_scale);
    let mut borrow: size_t = 0 as size_t;
    let mut count: size_t = 0;
    let mut val: ::core::ffi::c_int = 0;
    let mut diffptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    diff = _bc_new_num_nonzeroed_ex(diff_len, diff_scale, 0 as ::core::ffi::c_int != 0);
    let mut n1ptr: *const ::core::ffi::c_char = (*n1)
        .n_value
        .offset((*n1).n_len as isize)
        .offset((*n1).n_scale as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    let mut n2ptr: *const ::core::ffi::c_char = (*n2)
        .n_value
        .offset((*n2).n_len as isize)
        .offset((*n2).n_scale as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    diffptr = (*diff)
        .n_value
        .offset(diff_len as isize)
        .offset(diff_scale as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    if (*n1).n_scale != min_scale {
        count = (*n1).n_scale.wrapping_sub(min_scale);
        while php_zend_type_core::value_is_positive(count) {
            let fresh7 = n1ptr;
            n1ptr = n1ptr.offset(-1);
            let fresh8 = diffptr;
            diffptr = diffptr.offset(-1);
            *fresh8 = *fresh7;
            count = count.wrapping_sub(1);
        }
    } else {
        count = (*n2).n_scale.wrapping_sub(min_scale);
        while php_zend_type_core::value_is_positive(count) {
            let fresh9 = n2ptr;
            n2ptr = n2ptr.offset(-1);
            val = (-(*fresh9 as ::core::ffi::c_int) as size_t).wrapping_sub(borrow)
                as ::core::ffi::c_int;
            if val < 0 as ::core::ffi::c_int {
                val += BASE;
                borrow = 1 as size_t;
            } else {
                borrow = 0 as size_t;
            }
            let fresh10 = diffptr;
            diffptr = diffptr.offset(-1);
            *fresh10 = val as ::core::ffi::c_char;
            count = count.wrapping_sub(1);
        }
    }
    count = 0 as size_t;
    if min_bytes >= ::core::mem::size_of::<BC_VECTOR>() as usize {
        diffptr = diffptr.offset(1);
        n1ptr = n1ptr.offset(1);
        n2ptr = n2ptr.offset(1);
        while count.wrapping_add(::core::mem::size_of::<BC_VECTOR>() as size_t)
            <= min_bytes
        {
            diffptr = diffptr
                .offset(-(::core::mem::size_of::<BC_VECTOR>() as usize as isize));
            n1ptr = n1ptr
                .offset(-(::core::mem::size_of::<BC_VECTOR>() as usize as isize));
            n2ptr = n2ptr
                .offset(-(::core::mem::size_of::<BC_VECTOR>() as usize as isize));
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
            n1bytes = n1bytes.swap_bytes() as BC_VECTOR;
            n2bytes = n2bytes.swap_bytes() as BC_VECTOR;
            n1bytes = (n1bytes as ::core::ffi::c_ulong)
                .wrapping_sub(
                    n2bytes.wrapping_add(borrow as BC_VECTOR) as ::core::ffi::c_ulong,
                ) as BC_VECTOR as BC_VECTOR;
            let mut tmp_borrow: bool = n1bytes
                & (1 as ::core::ffi::c_int as BC_VECTOR)
                    << (8 as usize)
                        .wrapping_mul(::core::mem::size_of::<BC_VECTOR>() as usize)
                        .wrapping_sub(1 as usize) != 0;
            let mut borrow_mask: BC_VECTOR = ((n1bytes
                & (SWAR_ONES as BC_VECTOR).wrapping_mul(0x80 as BC_VECTOR))
                >> 7 as ::core::ffi::c_int)
                .wrapping_mul(0x6 as BC_VECTOR);
            n1bytes = (n1bytes & (SWAR_ONES as BC_VECTOR).wrapping_mul(0xf as BC_VECTOR))
                .wrapping_sub(borrow_mask);
            n1bytes = n1bytes.swap_bytes() as BC_VECTOR;
            memcpy(
                diffptr as *mut ::core::ffi::c_void,
                &raw mut n1bytes as *const ::core::ffi::c_void,
                ::core::mem::size_of::<BC_VECTOR>() as size_t,
            );
            borrow = tmp_borrow as size_t;
            count = (count as ::core::ffi::c_ulong)
                .wrapping_add(
                    ::core::mem::size_of::<BC_VECTOR>() as usize as ::core::ffi::c_ulong,
                ) as size_t as size_t;
        }
        diffptr = diffptr.offset(-1);
        n1ptr = n1ptr.offset(-1);
        n2ptr = n2ptr.offset(-1);
    }
    while count < min_bytes {
        let fresh11 = n1ptr;
        n1ptr = n1ptr.offset(-1);
        let fresh12 = n2ptr;
        n2ptr = n2ptr.offset(-1);
        val = ((*fresh11 as ::core::ffi::c_int - *fresh12 as ::core::ffi::c_int)
            as size_t)
            .wrapping_sub(borrow) as ::core::ffi::c_int;
        if val < 0 as ::core::ffi::c_int {
            val += BASE;
            borrow = 1 as size_t;
        } else {
            borrow = 0 as size_t;
        }
        let fresh13 = diffptr;
        diffptr = diffptr.offset(-1);
        *fresh13 = val as ::core::ffi::c_char;
        count = count.wrapping_add(1);
    }
    if diff_len != min_len {
        count = diff_len.wrapping_sub(min_len);
        while php_zend_type_core::value_is_positive(count) {
            let fresh14 = n1ptr;
            n1ptr = n1ptr.offset(-1);
            val = (*fresh14 as size_t).wrapping_sub(borrow) as ::core::ffi::c_int;
            if val < 0 as ::core::ffi::c_int {
                val += BASE;
                borrow = 1 as size_t;
            } else {
                borrow = 0 as size_t;
            }
            let fresh15 = diffptr;
            diffptr = diffptr.offset(-1);
            *fresh15 = val as ::core::ffi::c_char;
            count = count.wrapping_sub(1);
        }
    }
    _bc_rm_leading_zeros(diff);
    return diff;
}
pub const BASE: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
