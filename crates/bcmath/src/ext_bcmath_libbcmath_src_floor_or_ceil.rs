extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut bcmath_globals: zend_bcmath_globals;
    fn _bc_do_add(n1: bc_num, n2: bc_num) -> bc_num;
    fn _bc_new_num_ex(length: size_t, scale: size_t, persistent: bool) -> bc_num;
    fn _bc_free_num_ex(num: *mut bc_num, persistent: bool);
    fn bc_is_zero(num: bc_num) -> bool;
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
pub unsafe extern "C" fn bc_floor_or_ceil(
    mut num: bc_num,
    mut is_floor: bool,
) -> bc_num {
    let mut count: size_t = 0;
    let mut nptr: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut tmp: bc_num = ::core::ptr::null_mut::<bc_struct>();
    let mut result: bc_num = _bc_new_num_ex(
        (*num).n_len,
        0 as size_t,
        0 as ::core::ffi::c_int != 0,
    );
    (*result).n_sign = (*num).n_sign;
    memcpy(
        (*result).n_value as *mut ::core::ffi::c_void,
        (*num).n_value as *const ::core::ffi::c_void,
        (*num).n_len,
    );
    if !(php_zend_type_core::value_is_zero((*num).n_scale)
        || (*result).n_sign as ::core::ffi::c_uint
            == (if php_zend_type_core::value_is_nonzero(is_floor as ::core::ffi::c_int) {
                PLUS as ::core::ffi::c_int
            } else {
                MINUS as ::core::ffi::c_int
            }) as ::core::ffi::c_uint)
    {
        count = (*num).n_scale;
        nptr = (*num).n_value.offset((*num).n_len as isize);
        while php_zend_type_core::value_is_positive(count)
            && php_zend_type_core::value_is_zero(*nptr as ::core::ffi::c_int)
        {
            count = count.wrapping_sub(1);
            nptr = nptr.offset(1);
        }
        if !(php_zend_type_core::value_is_zero(count)) {
            tmp = _bc_do_add(result, bcmath_globals._one_);
            (*tmp).n_sign = (*result).n_sign;
            _bc_free_num_ex(&raw mut result, 0 as ::core::ffi::c_int != 0);
            result = tmp;
        }
    }
    if bc_is_zero(result) {
        (*result).n_sign = PLUS;
    }
    return result;
}
