pub type size_t = usize;
pub type sign = ::core::ffi::c_uint;
pub const MINUS: sign = 1;
pub const PLUS: sign = 0;
pub type bc_struct = php_zend_layout::BcStruct<sign>;
pub type bc_num = *mut bc_struct;
pub fn _bc_rm_leading_zeros(mut num: bc_num) {
    unsafe {
    while *(*num).n_value as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        && (*num).n_len > 1 as size_t
    {
        (*num).n_value = (*num).n_value.offset(1);
        (*num).n_len = (*num).n_len.wrapping_sub(1);
    }
    }
}
pub fn bc_rm_trailing_zeros(mut num: bc_num) {
    if php_zend_type_core::value_is_zero(php_zend_helpers::ptr_mut(num).n_scale) {
        return;
    }
    let mut end: *mut ::core::ffi::c_char = (php_zend_helpers::ptr_read(num))
        .n_value
        .wrapping_offset(php_zend_helpers::ptr_mut(num).n_len as isize)
        .wrapping_offset(php_zend_helpers::ptr_mut(num).n_scale as isize)
        .wrapping_offset(-(1 as ::core::ffi::c_int as isize));
    while php_zend_type_core::value_is_zero(php_zend_helpers::ptr_read(end) as ::core::ffi::c_int)
        && php_zend_type_core::value_is_positive(php_zend_helpers::ptr_mut(num).n_scale)
    {
        php_zend_helpers::ptr_mut(num).n_scale = php_zend_helpers::ptr_mut(num).n_scale.wrapping_sub(1);
        end = end.wrapping_offset(-1);
    }
    }
