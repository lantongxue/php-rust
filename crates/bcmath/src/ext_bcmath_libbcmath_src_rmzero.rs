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
#[no_mangle]
pub unsafe extern "C" fn _bc_rm_leading_zeros(mut num: bc_num) {
    while *(*num).n_value as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        && (*num).n_len > 1 as size_t
    {
        (*num).n_value = (*num).n_value.offset(1);
        (*num).n_len = (*num).n_len.wrapping_sub(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn bc_rm_trailing_zeros(mut num: bc_num) {
    if php_zend_type_core::value_is_zero((*num).n_scale) {
        return;
    }
    let mut end: *mut ::core::ffi::c_char = (*num)
        .n_value
        .offset((*num).n_len as isize)
        .offset((*num).n_scale as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    while php_zend_type_core::value_is_zero(*end as ::core::ffi::c_int)
        && php_zend_type_core::value_is_positive((*num).n_scale)
    {
        (*num).n_scale = (*num).n_scale.wrapping_sub(1);
        end = end.offset(-1);
    }
}
