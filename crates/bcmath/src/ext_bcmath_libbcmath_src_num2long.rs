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
pub unsafe extern "C" fn bc_num2long(mut num: bc_num) -> ::core::ffi::c_long {
    let mut val: ::core::ffi::c_long = 0 as ::core::ffi::c_long;
    let mut nptr: *const ::core::ffi::c_char = (*num).n_value;
    let mut index: size_t = (*num).n_len;
    while php_zend_type_core::value_is_positive(index) {
        let fresh0 = nptr;
        nptr = nptr.offset(1);
        let mut n: ::core::ffi::c_char = *fresh0;
        if val > LONG_MAX / BASE as ::core::ffi::c_long {
            return 0 as ::core::ffi::c_long;
        }
        val *= BASE as ::core::ffi::c_long;
        if val > LONG_MAX - n as ::core::ffi::c_long {
            return 0 as ::core::ffi::c_long;
        }
        val += n as ::core::ffi::c_long;
        index = index.wrapping_sub(1);
    }
    if (*num).n_sign as ::core::ffi::c_uint
        == PLUS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return val
    } else {
        return -val
    };
}
pub const LONG_MAX: ::core::ffi::c_long = __LONG_MAX__;
pub const BASE: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const __LONG_MAX__: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
