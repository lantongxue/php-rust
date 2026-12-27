pub type size_t = usize;
pub type sign = ::core::ffi::c_uint;
pub const MINUS: sign = 1;
pub const PLUS: sign = 0;
pub type bc_struct = php_zend_layout::BcStruct<sign>;
pub type bc_num = *mut bc_struct;
#[no_mangle]
pub unsafe extern "C" fn bc_is_neg(mut num: bc_num) -> bool {
    return (*num).n_sign as ::core::ffi::c_uint
        == MINUS as ::core::ffi::c_int as ::core::ffi::c_uint;
}
