extern "C" {
    fn _bc_new_num_ex(length: size_t, scale: size_t, persistent: bool) -> bc_num;
    fn _bc_free_num_ex(num: *mut bc_num, persistent: bool);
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
pub unsafe extern "C" fn bc_int2num(mut num: *mut bc_num, mut val: ::core::ffi::c_int) {
    let mut buffer: [::core::ffi::c_char; 30] = [0; 30];
    let mut bptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut vptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut ix: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut neg: ::core::ffi::c_char = 0 as ::core::ffi::c_char;
    if val < 0 as ::core::ffi::c_int {
        neg = 1 as ::core::ffi::c_char;
        val = -val;
    }
    bptr = &raw mut buffer as *mut ::core::ffi::c_char;
    let fresh0 = bptr;
    bptr = bptr.offset(1);
    *fresh0 = (val % BASE) as ::core::ffi::c_char;
    val = val / BASE;
    while val != 0 as ::core::ffi::c_int {
        let fresh1 = bptr;
        bptr = bptr.offset(1);
        *fresh1 = (val % BASE) as ::core::ffi::c_char;
        val = val / BASE;
        ix += 1;
    }
    _bc_free_num_ex(num, 0 as ::core::ffi::c_int != 0);
    *num = _bc_new_num_ex(ix as size_t, 0 as size_t, 0 as ::core::ffi::c_int != 0);
    if php_zend_type_core::value_is_nonzero(neg) {
        (**num).n_sign = MINUS;
    }
    vptr = (**num).n_value;
    loop {
        let fresh2 = ix;
        ix = ix - 1;
        if !(fresh2 > 0 as ::core::ffi::c_int) {
            break;
        }
        bptr = bptr.offset(-1);
        let fresh3 = vptr;
        vptr = vptr.offset(1);
        *fresh3 = *bptr;
    };
}
pub const BASE: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
