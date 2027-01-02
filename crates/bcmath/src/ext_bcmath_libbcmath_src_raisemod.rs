use crate::ext_bcmath_bcmath::bcmath_globals;
use crate::ext_bcmath_libbcmath_src_compare::_bc_do_compare;
use crate::ext_bcmath_libbcmath_src_divmod::bc_divmod;
use crate::ext_bcmath_libbcmath_src_divmod::bc_modulo;
use crate::ext_bcmath_libbcmath_src_init::_bc_new_num_ex;
use crate::ext_bcmath_libbcmath_src_init::_bc_free_num_ex;
use crate::ext_bcmath_libbcmath_src_init::bc_init_num;
use crate::ext_bcmath_libbcmath_src_neg::bc_is_neg;
use crate::ext_bcmath_libbcmath_src_recmul::bc_multiply;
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
pub type raise_mod_status = ::core::ffi::c_uint;
pub const MOD_IS_ZERO: raise_mod_status = 5;
pub const MOD_HAS_FRACTIONAL: raise_mod_status = 4;
pub const EXPO_IS_NEGATIVE: raise_mod_status = 3;
pub const EXPO_HAS_FRACTIONAL: raise_mod_status = 2;
pub const BASE_HAS_FRACTIONAL: raise_mod_status = 1;
pub const OK: raise_mod_status = 0;
pub fn bc_raisemod(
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
    if php_zend_type_core::value_is_nonzero(php_zend_helpers::ptr_mut(base).n_scale) {
        return BASE_HAS_FRACTIONAL;
    }
    if php_zend_type_core::value_is_nonzero(php_zend_helpers::ptr_mut(expo).n_scale) {
        return EXPO_HAS_FRACTIONAL;
    }
    if bc_is_neg(expo) {
        return EXPO_IS_NEGATIVE;
    }
    if php_zend_type_core::value_is_nonzero(php_zend_helpers::ptr_mut(mod_0).n_scale) {
        return MOD_HAS_FRACTIONAL;
    }
    if bc_is_zero(mod_0) {
        return MOD_IS_ZERO;
    }
    if _bc_do_compare(mod_0, php_zend_helpers::ptr_mut(bcmath_globals.as_ptr())._one_, php_zend_helpers::ptr_mut(mod_0).n_scale, false_0 != 0)
        as ::core::ffi::c_int == BCMATH_EQUAL as ::core::ffi::c_int
    {
        _bc_free_num_ex(result, false);
        php_zend_helpers::ptr_write(result, _bc_new_num_ex(1 as size_t, scale, false));
        return OK;
    }
    power = bc_copy_num(base);
    exponent = bc_copy_num(expo);
    modulus = bc_copy_num(mod_0);
    temp = bc_copy_num(php_zend_helpers::ptr_mut(bcmath_globals.as_ptr())._one_);
    bc_init_num(&raw mut parity);
    while !bc_is_zero(exponent) {
        bc_divmod(
            exponent,
            php_zend_helpers::ptr_mut(bcmath_globals.as_ptr())._two_,
            &raw mut exponent,
            &raw mut parity,
            0 as size_t,
        );
        if !bc_is_zero(parity) {
            let mut mul_ex: bc_num = bc_multiply(temp, power, scale);
            _bc_free_num_ex(&raw mut temp, false);
            temp = mul_ex;
            bc_modulo(temp, modulus, &raw mut temp, scale);
        }
        let mut mul_ex_0: bc_num = bc_multiply(power, power, scale);
        _bc_free_num_ex(&raw mut power, false);
        power = mul_ex_0;
        bc_modulo(power, modulus, &raw mut power, scale);
    }
    _bc_free_num_ex(&raw mut power, false);
    _bc_free_num_ex(&raw mut exponent, false);
    _bc_free_num_ex(&raw mut modulus, false);
    _bc_free_num_ex(result, false);
    _bc_free_num_ex(&raw mut parity, false);
    php_zend_helpers::ptr_write(result, temp);
    return OK;
    }
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
use php_zend_helpers::bc_copy_num;

