extern "C" {
    static mut bcmath_globals: zend_bcmath_globals;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_bcmath_globals {
    pub _zero_: bc_num,
    pub _one_: bc_num,
    pub _two_: bc_num,
    pub bc_precision: ::core::ffi::c_int,
    pub arena: *mut ::core::ffi::c_char,
    pub arena_offset: size_t,
}
pub type zend_bcmath_globals = _zend_bcmath_globals;
#[no_mangle]
pub unsafe extern "C" fn bc_is_zero_for_scale(
    mut num: bc_num,
    mut scale: size_t,
) -> bool {
    let mut count: size_t = 0;
    let mut nptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    if num == bcmath_globals._zero_ {
        return true_0 != 0;
    }
    if scale > (*num).n_scale {
        scale = (*num).n_scale;
    }
    count = (*num).n_len.wrapping_add(scale);
    nptr = (*num).n_value;
    while php_zend_type_core::value_is_positive(count)
        && {
            let fresh0 = nptr;
            nptr = nptr.offset(1);
            php_zend_type_core::value_is_zero(*fresh0 as ::core::ffi::c_int)
        }
    {
        count = count.wrapping_sub(1);
    }
    return php_zend_type_core::value_is_zero(count);
}
#[no_mangle]
pub unsafe extern "C" fn bc_is_zero(mut num: bc_num) -> bool {
    return bc_is_zero_for_scale(num, (*num).n_scale);
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
