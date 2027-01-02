use crate::ext_bcmath_bcmath::bcmath_globals;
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
pub fn bc_is_zero_for_scale(
    mut num: bc_num,
    mut scale: size_t,
) -> bool {
    let mut count: size_t = 0;
    let mut nptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if num == php_zend_helpers::ptr_mut(bcmath_globals.as_ptr())._zero_ {
        return true_0 != 0;
    }
    if scale > php_zend_helpers::ptr_mut(num).n_scale {
        scale = php_zend_helpers::ptr_mut(num).n_scale;
    }
    count = php_zend_helpers::ptr_mut(num).n_len.wrapping_add(scale);
    nptr = php_zend_helpers::ptr_mut(num).n_value;
    while php_zend_type_core::value_is_positive(count)
        && {
            let fresh0 = nptr;
            nptr = nptr.wrapping_offset(1);
            php_zend_type_core::value_is_zero(php_zend_helpers::ptr_read(fresh0) as ::core::ffi::c_int)
        }
    {
        count = count.wrapping_sub(1);
    }
    return php_zend_type_core::value_is_zero(count);
    }
pub fn bc_is_zero(mut num: bc_num) -> bool {
    return bc_is_zero_for_scale(num, php_zend_helpers::ptr_ref(num).n_scale);
    }
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
