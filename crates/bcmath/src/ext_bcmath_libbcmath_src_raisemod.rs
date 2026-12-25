extern "C" {
    static mut bcmath_globals: zend_bcmath_globals;
    fn _bc_do_compare(
        n1: bc_num,
        n2: bc_num,
        scale: size_t,
        use_sign: bool,
    ) -> bcmath_compare_result;
    fn _bc_new_num_ex(length: size_t, scale: size_t, persistent: bool) -> bc_num;
    fn _bc_free_num_ex(num: *mut bc_num, persistent: bool);
    fn bc_init_num(num: *mut bc_num);
    fn bc_is_zero(num: bc_num) -> bool;
    fn bc_is_neg(num: bc_num) -> bool;
    fn bc_multiply(n1: bc_num, n2: bc_num, scale: size_t) -> bc_num;
    fn bc_modulo(num1: bc_num, num2: bc_num, resul: *mut bc_num, scale: size_t) -> bool;
    fn bc_divmod(
        num1: bc_num,
        num2: bc_num,
        quo: *mut bc_num,
        rem: *mut bc_num,
        scale: size_t,
    ) -> bool;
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
pub type bcmath_compare_result = ::core::ffi::c_int;
pub const BCMATH_RIGHT_GREATER: bcmath_compare_result = -1;
pub const BCMATH_LEFT_GREATER: bcmath_compare_result = 1;
pub const BCMATH_EQUAL: bcmath_compare_result = 0;
pub type raise_mod_status = ::core::ffi::c_uint;
pub const MOD_IS_ZERO: raise_mod_status = 5;
pub const MOD_HAS_FRACTIONAL: raise_mod_status = 4;
pub const EXPO_IS_NEGATIVE: raise_mod_status = 3;
pub const EXPO_HAS_FRACTIONAL: raise_mod_status = 2;
pub const BASE_HAS_FRACTIONAL: raise_mod_status = 1;
pub const OK: raise_mod_status = 0;
#[no_mangle]
pub unsafe extern "C" fn bc_raisemod(
    mut base: bc_num,
    mut expo: bc_num,
    mut mod_0: bc_num,
    mut result: *mut bc_num,
    mut scale: size_t,
) -> raise_mod_status {
    let mut power: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut exponent: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut modulus: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut parity: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut temp: bc_num = ::core::ptr::null_mut::<bc_struct>();
    if php_zend_type_core::value_is_nonzero((*base).n_scale) {
        return BASE_HAS_FRACTIONAL;
    }
    if php_zend_type_core::value_is_nonzero((*expo).n_scale) {
        return EXPO_HAS_FRACTIONAL;
    }
    if bc_is_neg(expo) {
        return EXPO_IS_NEGATIVE;
    }
    if php_zend_type_core::value_is_nonzero((*mod_0).n_scale) {
        return MOD_HAS_FRACTIONAL;
    }
    if bc_is_zero(mod_0) {
        return MOD_IS_ZERO;
    }
    if _bc_do_compare(mod_0, bcmath_globals._one_, (*mod_0).n_scale, false_0 != 0)
        as ::core::ffi::c_int == BCMATH_EQUAL as ::core::ffi::c_int
    {
        _bc_free_num_ex(result, 0 as ::core::ffi::c_int != 0);
        *result = _bc_new_num_ex(1 as size_t, scale, 0 as ::core::ffi::c_int != 0);
        return OK;
    }
    power = bc_copy_num(base);
    exponent = bc_copy_num(expo);
    modulus = bc_copy_num(mod_0);
    temp = bc_copy_num(bcmath_globals._one_);
    bc_init_num(&raw mut parity);
    while !bc_is_zero(exponent) {
        bc_divmod(
            exponent,
            bcmath_globals._two_,
            &raw mut exponent,
            &raw mut parity,
            0 as size_t,
        );
        if !bc_is_zero(parity) {
            let mut mul_ex: bc_num = bc_multiply(temp, power, scale);
            _bc_free_num_ex(&raw mut temp, 0 as ::core::ffi::c_int != 0);
            temp = mul_ex;
            bc_modulo(temp, modulus, &raw mut temp, scale);
        }
        let mut mul_ex_0: bc_num = bc_multiply(power, power, scale);
        _bc_free_num_ex(&raw mut power, 0 as ::core::ffi::c_int != 0);
        power = mul_ex_0;
        bc_modulo(power, modulus, &raw mut power, scale);
    }
    _bc_free_num_ex(&raw mut power, 0 as ::core::ffi::c_int != 0);
    _bc_free_num_ex(&raw mut exponent, 0 as ::core::ffi::c_int != 0);
    _bc_free_num_ex(&raw mut modulus, 0 as ::core::ffi::c_int != 0);
    _bc_free_num_ex(result, 0 as ::core::ffi::c_int != 0);
    _bc_free_num_ex(&raw mut parity, 0 as ::core::ffi::c_int != 0);
    *result = temp;
    return OK;
}
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn bc_copy_num(mut num: bc_num) -> bc_num {
    (*num).n_refs = (*num).n_refs.wrapping_add(1);
    return num;
}
