extern "C" {
    fn _bc_do_compare(
        n1: bc_num,
        n2: bc_num,
        scale: size_t,
        use_sign: bool,
    ) -> bcmath_compare_result;
    fn _bc_do_add(n1: bc_num, n2: bc_num) -> bc_num;
    fn _bc_do_sub(n1: bc_num, n2: bc_num) -> bc_num;
    fn _bc_new_num_ex(length: size_t, scale: size_t, persistent: bool) -> bc_num;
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
pub type bcmath_compare_result = ::core::ffi::c_int;
pub const BCMATH_RIGHT_GREATER: bcmath_compare_result = -1;
pub const BCMATH_LEFT_GREATER: bcmath_compare_result = 1;
pub const BCMATH_EQUAL: bcmath_compare_result = 0;
#[no_mangle]
pub unsafe extern "C" fn bc_add(
    mut n1: bc_num,
    mut n2: bc_num,
    mut scale_min: size_t,
) -> bc_num {
    let mut sum: bc_num = ::core::ptr::null_mut::<bc_struct>();
    if (*n1).n_sign as ::core::ffi::c_uint == (*n2).n_sign as ::core::ffi::c_uint {
        sum = _bc_do_add(n1, n2);
        (*sum).n_sign = (*n1).n_sign;
    } else {
        match _bc_do_compare(n1, n2, scale_min, false_0 != 0) as ::core::ffi::c_int {
            -1 => {
                sum = _bc_do_sub(n2, n1);
                (*sum).n_sign = (*n2).n_sign;
            }
            0 => {
                sum = _bc_new_num_ex(
                    1 as size_t,
                    if scale_min
                        > (if (*n1).n_scale > (*n2).n_scale {
                            (*n1).n_scale
                        } else {
                            (*n2).n_scale
                        })
                    {
                        scale_min
                    } else if (*n1).n_scale > (*n2).n_scale {
                        (*n1).n_scale
                    } else {
                        (*n2).n_scale
                    },
                    0 as ::core::ffi::c_int != 0,
                );
            }
            1 => {
                sum = _bc_do_sub(n1, n2);
                (*sum).n_sign = (*n1).n_sign;
            }
            _ => {}
        }
    }
    return sum;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
