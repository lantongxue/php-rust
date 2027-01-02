use php_zend_helpers::sys::{calloc, free};
use php_zend_helpers::sys::{printf};

pub type size_t = usize;
pub type _xdebug_set = php_zend_layout::XdebugSet;
pub type xdebug_set = _xdebug_set;
#[no_mangle]
pub extern "C" fn xdebug_set_create(
    mut size: ::core::ffi::c_uint,
) -> *mut xdebug_set {
    unsafe {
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
}
pub fn xdebug_set_free(mut set: *mut xdebug_set) {
    {
    php_zend_helpers::c_free(php_zend_helpers::ptr_mut_c(set).setinfo as *mut ::core::ffi::c_void);
    php_zend_helpers::c_free(set as *mut ::core::ffi::c_void);
    }
}
pub fn xdebug_set_add(
    mut set: *mut xdebug_set,
    mut position: ::core::ffi::c_uint,
) {
    unsafe {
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
}
pub fn xdebug_set_remove(
    mut set: *mut xdebug_set,
    mut position: ::core::ffi::c_uint,
) {
    unsafe {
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
}
pub fn xdebug_set_in_ex(
    mut set: *mut xdebug_set,
    mut position: ::core::ffi::c_uint,
    mut noisy: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut byte: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    let mut bit: ::core::ffi::c_uint = 0;
    byte = (php_zend_helpers::ptr_read(set))
        .setinfo
        .wrapping_offset(position.wrapping_div(8 as ::core::ffi::c_uint) as isize)
        as *mut ::core::ffi::c_uchar;
    bit = position.wrapping_rem(8 as ::core::ffi::c_uint);
    return php_zend_helpers::ptr_read(byte) as ::core::ffi::c_int & (1 as ::core::ffi::c_int) << bit;
    }

