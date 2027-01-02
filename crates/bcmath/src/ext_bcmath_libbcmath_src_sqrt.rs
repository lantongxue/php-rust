use crate::ext_bcmath_bcmath::bcmath_globals;
use crate::ext_bcmath_libbcmath_src_add::bc_add;
use crate::ext_bcmath_libbcmath_src_compare::bc_compare;
use crate::ext_bcmath_libbcmath_src_div::bc_divide;
use crate::ext_bcmath_libbcmath_src_init::_bc_new_num_ex;
use crate::ext_bcmath_libbcmath_src_init::_bc_free_num_ex;
use crate::ext_bcmath_libbcmath_src_init::bc_init_num;
use crate::ext_bcmath_libbcmath_src_int2num::bc_int2num;
use crate::ext_bcmath_libbcmath_src_nearzero::bc_is_near_zero;
use crate::ext_bcmath_libbcmath_src_neg::bc_is_neg;
use crate::ext_bcmath_libbcmath_src_raise::bc_raise_bc_exponent;
use crate::ext_bcmath_libbcmath_src_recmul::bc_multiply;
use crate::ext_bcmath_libbcmath_src_sub::bc_sub;
use crate::ext_bcmath_libbcmath_src_zero::bc_is_zero;
unsafe extern "C" {
}
pub type size_t = usize;
pub type sign = ::core::ffi::c_uint;
pub const MINUS: sign = 1;
pub const PLUS: sign = 0;
pub type bc_struct = php_zend_layout::BcStruct<sign>;
pub type bc_num = *mut bc_struct;
pub type _zend_bcmath_globals = php_zend_layout::ZendBcmathGlobals<bc_num>;
pub type zend_bcmath_globals = _zend_bcmath_globals;
pub type bcmath_compare_result = ::core::ffi::c_int;
pub const BCMATH_RIGHT_GREATER: bcmath_compare_result = -1;
pub const BCMATH_LEFT_GREATER: bcmath_compare_result = 1;
pub const BCMATH_EQUAL: bcmath_compare_result = 0;
pub fn bc_sqrt(mut num: *mut bc_num, mut scale: size_t) -> bool {
    unsafe {
    let local_num: bc_num = *num;
    if bc_is_neg(local_num) {
        return false_0 != 0;
    }
    if bc_is_zero(local_num) {
        _bc_free_num_ex(num, false);
        *num = bc_copy_num((*bcmath_globals.as_ptr())._zero_);
        return true_0 != 0;
    }
    let mut num_cmp_one: bcmath_compare_result = bc_compare(
        local_num,
        (*bcmath_globals.as_ptr())._one_,
        (*local_num).n_scale,
    );
    if num_cmp_one as ::core::ffi::c_int == BCMATH_EQUAL as ::core::ffi::c_int {
        _bc_free_num_ex(num, false);
        *num = bc_copy_num((*bcmath_globals.as_ptr())._one_);
        return true_0 != 0;
    }
    let mut cscale: size_t = 0;
    let mut guess: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut guess1: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut point5: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut diff: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut rscale: size_t = if scale > (*local_num).n_scale {
        scale
    } else {
        (*local_num).n_scale
    };
    bc_init_num(&raw mut guess1);
    bc_init_num(&raw mut diff);
    point5 = _bc_new_num_ex(1 as size_t, 1 as size_t, false);
    *(*point5).n_value.offset(1 as ::core::ffi::c_int as isize) = 5
        as ::core::ffi::c_char;
    if num_cmp_one as ::core::ffi::c_int == BCMATH_RIGHT_GREATER as ::core::ffi::c_int {
        guess = bc_copy_num((*bcmath_globals.as_ptr())._one_);
        cscale = (*local_num).n_scale;
    } else {
        bc_init_num(&raw mut guess);
        bc_int2num(&raw mut guess, 10 as ::core::ffi::c_int);
        bc_int2num(&raw mut guess1, (*local_num).n_len as ::core::ffi::c_int);
        let mut mul_ex: bc_num = bc_multiply(guess1, point5, 0 as size_t);
        _bc_free_num_ex(&raw mut guess1, false);
        guess1 = mul_ex;
        (*guess1).n_scale = 0 as size_t;
        bc_raise_bc_exponent(guess, guess1, &raw mut guess, 0 as size_t);
        _bc_free_num_ex(&raw mut guess1, false);
        cscale = 3 as size_t;
    }
    let mut done: bool = false_0 != 0;
    while !done {
        _bc_free_num_ex(&raw mut guess1, false);
        guess1 = bc_copy_num(guess);
        bc_divide(*num, guess, &raw mut guess, cscale);
        let mut add_ex: bc_num = bc_add(guess, guess1, 0 as size_t);
        _bc_free_num_ex(&raw mut guess, false);
        guess = add_ex;
        let mut mul_ex_0: bc_num = bc_multiply(guess, point5, cscale);
        _bc_free_num_ex(&raw mut guess, false);
        guess = mul_ex_0;
        let mut sub_ex: bc_num = bc_sub(guess, guess1, cscale.wrapping_add(1 as size_t));
        _bc_free_num_ex(&raw mut diff, false);
        diff = sub_ex;
        if bc_is_near_zero(diff, cscale) {
            if cscale < rscale.wrapping_add(1 as size_t) {
                cscale = if cscale.wrapping_mul(3 as size_t)
                    > rscale.wrapping_add(1 as size_t)
                {
                    rscale.wrapping_add(1 as size_t)
                } else {
                    cscale.wrapping_mul(3 as size_t)
                };
            } else {
                done = true_0 != 0;
            }
        }
    }
    _bc_free_num_ex(num, false);
    bc_divide(guess, (*bcmath_globals.as_ptr())._one_, num, rscale);
    _bc_free_num_ex(&raw mut guess, false);
    _bc_free_num_ex(&raw mut guess1, false);
    _bc_free_num_ex(&raw mut point5, false);
    _bc_free_num_ex(&raw mut diff, false);
    return true_0 != 0;
    }
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
use php_zend_helpers::bc_copy_num;

