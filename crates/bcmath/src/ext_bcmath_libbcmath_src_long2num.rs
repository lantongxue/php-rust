extern "C" {
    static mut bcmath_globals: zend_bcmath_globals;
    fn bc_copy_and_toggle_bcd(
        dest: *mut ::core::ffi::c_char,
        source: *const ::core::ffi::c_char,
        source_end: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn _bc_new_num_nonzeroed_ex(
        length: size_t,
        scale: size_t,
        persistent: bool,
    ) -> bc_num;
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
pub type __int64_t = i64;
pub type int64_t = __int64_t;
pub type zend_long = int64_t;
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
pub const LONG_MIN_DIGITS: [::core::ffi::c_char; 20] = unsafe {
    ::core::mem::transmute::<
        [u8; 20],
        [::core::ffi::c_char; 20],
    >(*b"9223372036854775808\0")
};
pub const BC_LONG_MAX_DIGITS: usize = (::core::mem::size_of::<
    [::core::ffi::c_char; 20],
>() as usize)
    .wrapping_sub(1 as usize);
#[no_mangle]
pub unsafe extern "C" fn bc_long2num(mut lval: zend_long) -> bc_num {
    let mut num: bc_num = ::core::ptr::null_mut::<bc_struct>();
    if (php_zend_type_core::value_is_zero(lval)) as ::core::ffi::c_int as ::core::ffi::c_long != 0 {
        num = bc_copy_num(bcmath_globals._zero_);
        return num;
    }
    let mut negative: bool = php_zend_type_core::value_is_negative(lval);
    if (lval == -(9223372036854775807 as zend_long) - 1 as zend_long)
        as ::core::ffi::c_int as ::core::ffi::c_long != 0
    {
        num = _bc_new_num_nonzeroed_ex(
            (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t)
                .wrapping_sub(1 as size_t),
            0 as size_t,
            0 as ::core::ffi::c_int != 0,
        );
        let mut ptr: *const ::core::ffi::c_char = LONG_MIN_DIGITS.as_ptr();
        bc_copy_and_toggle_bcd(
            (*num).n_value,
            ptr,
            ptr.offset(BC_LONG_MAX_DIGITS as isize),
        );
        (*num).n_sign = MINUS;
        return num;
    } else if negative {
        lval = -lval;
    }
    let mut tmp: zend_long = lval;
    let mut len: size_t = 0 as size_t;
    while php_zend_type_core::value_is_positive(tmp) {
        tmp /= BASE as zend_long;
        len = len.wrapping_add(1);
    }
    num = _bc_new_num_nonzeroed_ex(len, 0 as size_t, 0 as ::core::ffi::c_int != 0);
    let mut ptr_0: *mut ::core::ffi::c_char = (*num)
        .n_value
        .offset(len as isize)
        .offset(-(1 as ::core::ffi::c_int as isize));
    while php_zend_type_core::value_is_positive(len) {
        let fresh0 = ptr_0;
        ptr_0 = ptr_0.offset(-1);
        *fresh0 = (lval % BASE as zend_long) as ::core::ffi::c_char;
        lval /= BASE as zend_long;
        len = len.wrapping_sub(1);
    }
    (*num).n_sign = (if php_zend_type_core::value_is_nonzero(negative as ::core::ffi::c_int) {
        MINUS as ::core::ffi::c_int
    } else {
        PLUS as ::core::ffi::c_int
    }) as sign;
    return num;
}
pub const BASE: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn bc_copy_num(mut num: bc_num) -> bc_num {
    (*num).n_refs = (*num).n_refs.wrapping_add(1);
    return num;
}
