extern "C" {
    fn _bc_free_num_ex(num: *mut bc_num, persistent: bool);
    fn bc_init_num(num: *mut bc_num);
    fn bc_is_zero(num: bc_num) -> bool;
    fn bc_sub(n1: bc_num, n2: bc_num, scale_min: size_t) -> bc_num;
    fn bc_multiply(n1: bc_num, n2: bc_num, scale: size_t) -> bc_num;
    fn bc_divide(n1: bc_num, n2: bc_num, quot: *mut bc_num, scale: size_t) -> bool;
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
#[no_mangle]
pub unsafe extern "C" fn bc_divmod(
    mut num1: bc_num,
    mut num2: bc_num,
    mut quot: *mut bc_num,
    mut rem: *mut bc_num,
    mut scale: size_t,
) -> bool {
    let mut quotient: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut temp: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut rscale: size_t = 0;
    if bc_is_zero(num2) {
        return false_0 != 0;
    }
    rscale = if (*num1).n_scale > (*num2).n_scale.wrapping_add(scale) {
        (*num1).n_scale
    } else {
        (*num2).n_scale.wrapping_add(scale)
    };
    bc_init_num(&raw mut temp);
    bc_divide(num1, num2, &raw mut temp, 0 as size_t);
    if php_zend_type_core::ptr_is_present(quot.is_null()) {
        quotient = bc_copy_num(temp);
    }
    let mut mul_ex: bc_num = bc_multiply(temp, num2, rscale);
    _bc_free_num_ex(&raw mut temp, 0 as ::core::ffi::c_int != 0);
    temp = mul_ex;
    let mut sub_ex: bc_num = bc_sub(num1, temp, rscale);
    _bc_free_num_ex(rem, 0 as ::core::ffi::c_int != 0);
    *rem = sub_ex;
    _bc_free_num_ex(&raw mut temp, 0 as ::core::ffi::c_int != 0);
    if php_zend_type_core::ptr_is_present(quot.is_null()) {
        _bc_free_num_ex(quot, 0 as ::core::ffi::c_int != 0);
        *quot = quotient;
    }
    (**rem).n_scale = if scale > (**rem).n_scale { (**rem).n_scale } else { scale };
    if bc_is_zero(*rem) {
        (**rem).n_sign = PLUS;
        (**rem).n_scale = 0 as size_t;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn bc_modulo(
    mut num1: bc_num,
    mut num2: bc_num,
    mut result: *mut bc_num,
    mut scale: size_t,
) -> bool {
    return bc_divmod(num1, num2, ::core::ptr::null_mut::<bc_num>(), result, scale);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn bc_copy_num(mut num: bc_num) -> bc_num {
    (*num).n_refs = (*num).n_refs.wrapping_add(1);
    return num;
}
