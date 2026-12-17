extern "C" {
    static mut bcmath_globals: zend_bcmath_globals;
    fn _bc_new_num_ex(length: size_t, scale: size_t, persistent: bool) -> bc_num;
    fn _bc_free_num_ex(num: *mut bc_num, persistent: bool);
    fn bc_init_num(num: *mut bc_num);
    fn bc_int2num(num: *mut bc_num, val: ::core::ffi::c_int);
    fn bc_compare(n1: bc_num, n2: bc_num, scale: size_t) -> bcmath_compare_result;
    fn bc_is_zero(num: bc_num) -> bool;
    fn bc_is_near_zero(num: bc_num, scale: size_t) -> bool;
    fn bc_is_neg(num: bc_num) -> bool;
    fn bc_add(n1: bc_num, n2: bc_num, scale_min: size_t) -> bc_num;
    fn bc_sub(n1: bc_num, n2: bc_num, scale_min: size_t) -> bc_num;
    fn bc_multiply(n1: bc_num, n2: bc_num, scale: size_t) -> bc_num;
    fn bc_divide(n1: bc_num, n2: bc_num, quot: *mut bc_num, scale: size_t) -> bool;
    fn bc_raise_bc_exponent(
        base: bc_num,
        exponent: bc_num,
        resul: *mut bc_num,
        scale: size_t,
    );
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
#[no_mangle]
pub unsafe extern "C" fn bc_sqrt(mut num: *mut bc_num, mut scale: size_t) -> bool {
    let local_num: bc_num = *num;
    if bc_is_neg(local_num) {
        return false_0 != 0;
    }
    if bc_is_zero(local_num) {
        _bc_free_num_ex(num, 0 as ::core::ffi::c_int != 0);
        *num = bc_copy_num(bcmath_globals._zero_);
        return true_0 != 0;
    }
    let mut num_cmp_one: bcmath_compare_result = bc_compare(
        local_num,
        bcmath_globals._one_,
        (*local_num).n_scale,
    );
    if num_cmp_one as ::core::ffi::c_int == BCMATH_EQUAL as ::core::ffi::c_int {
        _bc_free_num_ex(num, 0 as ::core::ffi::c_int != 0);
        *num = bc_copy_num(bcmath_globals._one_);
        return true_0 != 0;
    }
    let mut cscale: size_t = 0;
    let mut guess: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut guess1: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut point5: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut diff: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut rscale: size_t = if scale > (*local_num).n_scale {
        scale
    } else {
        (*local_num).n_scale
    };
    bc_init_num(&raw mut guess1);
    bc_init_num(&raw mut diff);
    point5 = _bc_new_num_ex(1 as size_t, 1 as size_t, 0 as ::core::ffi::c_int != 0);
    *(*point5).n_value.offset(1 as ::core::ffi::c_int as isize) = 5
        as ::core::ffi::c_char;
    if num_cmp_one as ::core::ffi::c_int == BCMATH_RIGHT_GREATER as ::core::ffi::c_int {
        guess = bc_copy_num(bcmath_globals._one_);
        cscale = (*local_num).n_scale;
    } else {
        bc_init_num(&raw mut guess);
        bc_int2num(&raw mut guess, 10 as ::core::ffi::c_int);
        bc_int2num(&raw mut guess1, (*local_num).n_len as ::core::ffi::c_int);
        let mut mul_ex: bc_num = bc_multiply(guess1, point5, 0 as size_t);
        _bc_free_num_ex(&raw mut guess1, 0 as ::core::ffi::c_int != 0);
        guess1 = mul_ex;
        (*guess1).n_scale = 0 as size_t;
        bc_raise_bc_exponent(guess, guess1, &raw mut guess, 0 as size_t);
        _bc_free_num_ex(&raw mut guess1, 0 as ::core::ffi::c_int != 0);
        cscale = 3 as size_t;
    }
    let mut done: bool = false_0 != 0;
    while !done {
        _bc_free_num_ex(&raw mut guess1, 0 as ::core::ffi::c_int != 0);
        guess1 = bc_copy_num(guess);
        bc_divide(*num, guess, &raw mut guess, cscale);
        let mut add_ex: bc_num = bc_add(guess, guess1, 0 as size_t);
        _bc_free_num_ex(&raw mut guess, 0 as ::core::ffi::c_int != 0);
        guess = add_ex;
        let mut mul_ex_0: bc_num = bc_multiply(guess, point5, cscale);
        _bc_free_num_ex(&raw mut guess, 0 as ::core::ffi::c_int != 0);
        guess = mul_ex_0;
        let mut sub_ex: bc_num = bc_sub(guess, guess1, cscale.wrapping_add(1 as size_t));
        _bc_free_num_ex(&raw mut diff, 0 as ::core::ffi::c_int != 0);
        diff = sub_ex;
        if bc_is_near_zero(diff, cscale) {
            if cscale < rscale.wrapping_add(1 as size_t) {
                cscale = if cscale.wrapping_mul(3 as size_t)
                    > rscale.wrapping_add(1 as size_t)
                {
                    rscale.wrapping_add(1 as size_t)
                } else {
                    cscale.wrapping_mul(3 as size_t)
                };
            } else {
                done = true_0 != 0;
            }
        }
    }
    _bc_free_num_ex(num, 0 as ::core::ffi::c_int != 0);
    bc_divide(guess, bcmath_globals._one_, num, rscale);
    _bc_free_num_ex(&raw mut guess, 0 as ::core::ffi::c_int != 0);
    _bc_free_num_ex(&raw mut guess1, 0 as ::core::ffi::c_int != 0);
    _bc_free_num_ex(&raw mut point5, 0 as ::core::ffi::c_int != 0);
    _bc_free_num_ex(&raw mut diff, 0 as ::core::ffi::c_int != 0);
    return true_0 != 0;
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn bc_copy_num(mut num: bc_num) -> bc_num {
    (*num).n_refs = (*num).n_refs.wrapping_add(1);
    return num;
}
