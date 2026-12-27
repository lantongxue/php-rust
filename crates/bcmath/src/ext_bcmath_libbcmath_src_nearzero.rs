pub type size_t = usize;
pub type sign = ::core::ffi::c_uint;
pub const MINUS: sign = 1;
pub const PLUS: sign = 0;
pub type bc_struct = php_zend_layout::BcStruct<sign>;
pub type bc_num = *mut bc_struct;
#[no_mangle]
pub unsafe extern "C" fn bc_is_near_zero(mut num: bc_num, mut scale: size_t) -> bool {
    if scale > (*num).n_scale {
        scale = (*num).n_scale;
    }
    let mut count: size_t = (*num).n_len.wrapping_add(scale);
    let mut nptr: *const ::core::ffi::c_char = (*num).n_value;
    while php_zend_type_core::value_is_positive(count)
        && {
            let fresh0 = nptr;
            nptr = nptr.offset(1);
            php_zend_type_core::value_is_zero(*fresh0 as ::core::ffi::c_int)
        }
    {
        count = count.wrapping_sub(1);
    }
    return php_zend_type_core::value_is_zero(count)
        || php_zend_type_core::value_is_one(count)
            && {
                nptr = nptr.offset(-1);
                php_zend_type_core::value_is_one(*nptr as ::core::ffi::c_int)
            };
}
