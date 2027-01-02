use crate::ext_bcmath_libbcmath_src_compare::_bc_do_compare;
use crate::ext_bcmath_libbcmath_src_doaddsub::_bc_do_add;
use crate::ext_bcmath_libbcmath_src_doaddsub::_bc_do_sub;
use crate::ext_bcmath_libbcmath_src_init::_bc_new_num_ex;
unsafe extern "C" {
}
pub type size_t = usize;
pub type sign = ::core::ffi::c_uint;
pub const MINUS: sign = 1;
pub const PLUS: sign = 0;
pub type bc_struct = php_zend_layout::BcStruct<sign>;
pub type bc_num = *mut bc_struct;
pub type bcmath_compare_result = ::core::ffi::c_int;
pub const BCMATH_RIGHT_GREATER: bcmath_compare_result = -1;
pub const BCMATH_LEFT_GREATER: bcmath_compare_result = 1;
pub const BCMATH_EQUAL: bcmath_compare_result = 0;
pub fn bc_add(
    mut n1: bc_num,
    mut n2: bc_num,
    mut scale_min: size_t,
) -> bc_num {
    let mut sum: bc_num = ::core::ptr::null_mut::<bc_struct>();
    if php_zend_helpers::ptr_mut(n1).n_sign as ::core::ffi::c_uint == php_zend_helpers::ptr_mut(n2).n_sign as ::core::ffi::c_uint {
        sum = _bc_do_add(n1, n2);
        php_zend_helpers::ptr_mut(sum).n_sign = php_zend_helpers::ptr_mut(n1).n_sign;
    } else {
        match _bc_do_compare(n1, n2, scale_min, false_0 != 0) as ::core::ffi::c_int {
            -1 => {
                sum = _bc_do_sub(n2, n1);
                php_zend_helpers::ptr_mut(sum).n_sign = php_zend_helpers::ptr_mut(n2).n_sign;
            }
            0 => {
                sum = _bc_new_num_ex(
                    1 as size_t,
                    if scale_min
                        > (if php_zend_helpers::ptr_mut(n1).n_scale > php_zend_helpers::ptr_mut(n2).n_scale {
                            php_zend_helpers::ptr_mut(n1).n_scale
                        } else {
                            php_zend_helpers::ptr_mut(n2).n_scale
                        })
                    {
                        scale_min
                    } else if php_zend_helpers::ptr_mut(n1).n_scale > php_zend_helpers::ptr_mut(n2).n_scale {
                        (php_zend_helpers::ptr_mut(n1)).n_scale
                    } else {
                        (php_zend_helpers::ptr_mut(n2)).n_scale
                    },
                    false,
                );
            }
            1 => {
                sum = _bc_do_sub(n1, n2);
                (php_zend_helpers::ptr_mut(sum)).n_sign = (php_zend_helpers::ptr_mut(n1)).n_sign;
            }
            _ => {}
        }
    }
    return sum;
    }
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
