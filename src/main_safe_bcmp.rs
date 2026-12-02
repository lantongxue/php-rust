pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type zend_ulong = uint64_t;
pub type zend_string = _zend_string;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_string {
    pub gc: zend_refcounted_h,
    pub h: zend_ulong,
    pub len: size_t,
    pub val: [::core::ffi::c_char; 1],
}
pub type zend_refcounted_h = _zend_refcounted_h;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _zend_refcounted_h {
    pub refcount: uint32_t,
    pub u: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub type_info: uint32_t,
}
#[no_mangle]
pub unsafe extern "C" fn php_safe_bcmp(
    mut a: *const zend_string,
    mut b: *const zend_string,
) -> ::core::ffi::c_int {
    let mut ua: *const ::core::ffi::c_uchar =
        &raw const (*a).val as *const ::core::ffi::c_char as *const ::core::ffi::c_uchar;
    let mut ub: *const ::core::ffi::c_uchar =
        &raw const (*b).val as *const ::core::ffi::c_char as *const ::core::ffi::c_uchar;
    let mut i: size_t = 0 as size_t;
    let mut r: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (*a).len != (*b).len {
        return -(1 as ::core::ffi::c_int);
    }
    while i < (*a).len {
        r |= *ua.offset(i as isize) as ::core::ffi::c_int
            ^ *ub.offset(i as isize) as ::core::ffi::c_int;
        i = i.wrapping_add(1);
    }
    return r;
}
