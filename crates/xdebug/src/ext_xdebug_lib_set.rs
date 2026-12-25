extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
}
pub type size_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _xdebug_set {
    pub size: ::core::ffi::c_uint,
    pub setinfo: *mut ::core::ffi::c_uchar,
}
pub type xdebug_set = _xdebug_set;
#[no_mangle]
pub unsafe extern "C" fn xdebug_set_create(
    mut size: ::core::ffi::c_uint,
) -> *mut xdebug_set {
    let mut tmp: *mut xdebug_set = ::core::ptr::null_mut::<xdebug_set>();
    tmp = calloc(1 as size_t, ::core::mem::size_of::<xdebug_set>() as size_t)
        as *mut xdebug_set;
    (*tmp).size = size;
    size = size
        .wrapping_div(8 as ::core::ffi::c_uint)
        .wrapping_add(1 as ::core::ffi::c_uint)
        .wrapping_add(
            (size.wrapping_rem(8 as ::core::ffi::c_uint) != 0 as ::core::ffi::c_uint)
                as ::core::ffi::c_int as ::core::ffi::c_uint,
        );
    (*tmp).setinfo = calloc(1 as size_t, size as size_t) as *mut ::core::ffi::c_uchar;
    return tmp;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_set_free(mut set: *mut xdebug_set) {
    free((*set).setinfo as *mut ::core::ffi::c_void);
    free(set as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_set_add(
    mut set: *mut xdebug_set,
    mut position: ::core::ffi::c_uint,
) {
    let mut byte: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut bit: ::core::ffi::c_uint = 0;
    byte = (*set)
        .setinfo
        .offset(position.wrapping_div(8 as ::core::ffi::c_uint) as isize)
        as *mut ::core::ffi::c_uchar;
    bit = position.wrapping_rem(8 as ::core::ffi::c_uint);
    *byte = (*byte as ::core::ffi::c_int | (1 as ::core::ffi::c_int) << bit)
        as ::core::ffi::c_uchar;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_set_remove(
    mut set: *mut xdebug_set,
    mut position: ::core::ffi::c_uint,
) {
    let mut byte: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut bit: ::core::ffi::c_uint = 0;
    byte = (*set)
        .setinfo
        .offset(position.wrapping_div(8 as ::core::ffi::c_uint) as isize)
        as *mut ::core::ffi::c_uchar;
    bit = position.wrapping_rem(8 as ::core::ffi::c_uint);
    *byte = (*byte as ::core::ffi::c_int & !((1 as ::core::ffi::c_int) << bit))
        as ::core::ffi::c_uchar;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_set_in_ex(
    mut set: *mut xdebug_set,
    mut position: ::core::ffi::c_uint,
    mut noisy: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut byte: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut bit: ::core::ffi::c_uint = 0;
    byte = (*set)
        .setinfo
        .offset(position.wrapping_div(8 as ::core::ffi::c_uint) as isize)
        as *mut ::core::ffi::c_uchar;
    bit = position.wrapping_rem(8 as ::core::ffi::c_uint);
    return *byte as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << bit;
}
#[no_mangle]
pub unsafe extern "C" fn xdebug_set_dump(mut set: *mut xdebug_set) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*set).size {
        if xdebug_set_in_ex(set, i, 0 as ::core::ffi::c_int) != 0 {
            printf(b"%02d \0" as *const u8 as *const ::core::ffi::c_char, i);
        }
        i = i.wrapping_add(1);
    }
}
