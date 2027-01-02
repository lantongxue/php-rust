
use php_zend_core::zend_alloc::_safe_erealloc;
use php_zend_core::zend_alloc::_safe_realloc;
use php_zend_helpers::sys::{free};

// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.

pub type size_t = usize;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fpm_array_s {
    pub data: *mut ::core::ffi::c_void,
    pub sz: size_t,
    pub used: size_t,
    pub allocated: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct cleanup_s {
    pub type_0: ::core::ffi::c_int,
    pub cleanup: php_zend_layout::OptRustFn2<::core::ffi::c_int, *mut ::core::ffi::c_void, ()>,
    pub arg: *mut ::core::ffi::c_void,
}
static cleanups: php_zend_helpers::SyncCell<fpm_array_s> = php_zend_helpers::SyncCell::new(fpm_array_s {
    data: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    sz: ::core::mem::size_of::<cleanup_s>() as size_t,
    used: 0,
    allocated: 0,
});
pub fn fpm_cleanup_add(
    mut type_0: ::core::ffi::c_int,
    mut cleanup: php_zend_layout::OptRustFn2<::core::ffi::c_int, *mut ::core::ffi::c_void, ()>,
    mut arg: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut c: *mut cleanup_s = ::core::ptr::null_mut::<cleanup_s>();
    c = fpm_array_push(cleanups.as_ptr()) as *mut cleanup_s;
    if php_zend_type_core::ptr_is_absent(c.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    php_zend_helpers::ptr_mut(c).type_0 = type_0;
    php_zend_helpers::ptr_mut(c).cleanup = cleanup;
    php_zend_helpers::ptr_mut(c).arg = arg;
    return 0 as ::core::ffi::c_int;
    }
pub fn fpm_cleanups_run(mut type_0: ::core::ffi::c_int) {
    let mut c: *mut cleanup_s = fpm_array_item_last(cleanups.as_ptr()) as *mut cleanup_s;
    let mut cl: ::core::ffi::c_int = php_zend_helpers::ptr_mut(cleanups.as_ptr()).used as ::core::ffi::c_int;
    loop {
        let fresh0 = cl;
        cl = cl - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh0)) {
            break;
        }
        if php_zend_helpers::ptr_mut(c).type_0 & type_0 != 0 {
            php_zend_helpers::ptr_mut(c).cleanup.expect("non-null function pointer")(type_0, php_zend_helpers::ptr_mut(c).arg);
        }
        c = c.wrapping_offset(-1);
    }
    fpm_array_free(cleanups.as_ptr());
    }
#[inline]
pub(crate) fn fpm_array_item(
    mut a: *mut fpm_array_s,
    mut n: ::core::ffi::c_uint,
) -> *mut ::core::ffi::c_void {
    let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    ret = (php_zend_helpers::ptr_mut(a).data as *mut ::core::ffi::c_char)
        .wrapping_offset(php_zend_helpers::ptr_mut(a).sz.wrapping_mul(n as size_t) as isize);
    return ret as *mut ::core::ffi::c_void;
    }
#[inline]
fn fpm_array_item_last(
    mut a: *mut fpm_array_s,
) -> *mut ::core::ffi::c_void {
    return fpm_array_item(a, php_zend_helpers::ptr_ref(a).used.wrapping_sub(1 as size_t) as ::core::ffi::c_uint);
    }
#[inline]
pub(crate) fn fpm_array_push(
    mut a: *mut fpm_array_s,
) -> *mut ::core::ffi::c_void {
    unsafe {
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*a).used == (*a).allocated {
        let mut new_allocated: size_t = if php_zend_type_core::value_is_nonzero((*a).allocated) {
            (*a).allocated.wrapping_mul(2 as size_t)
        } else {
            20 as size_t
        };
        let mut new_ptr: *mut ::core::ffi::c_void = if true {
            _safe_realloc((*a).data, (*a).sz, new_allocated, 0 as size_t)
        } else {
            _safe_erealloc((*a).data, (*a).sz, new_allocated, 0 as size_t)
        };
        if php_zend_type_core::ptr_is_absent(new_ptr.is_null()) {
            return ::core::ptr::null_mut::<::core::ffi::c_void>();
        }
        (*a).data = new_ptr;
        (*a).allocated = new_allocated;
    }
    ret = fpm_array_item(a, (*a).used as ::core::ffi::c_uint);
    (*a).used = (*a).used.wrapping_add(1);
    return ret;
    }
}
#[inline]
pub(crate) fn fpm_array_free(mut a: *mut fpm_array_s) {
    {
    php_zend_helpers::c_free(php_zend_helpers::ptr_mut_c(a).data);
    php_zend_helpers::ptr_mut_c(a).data = ::core::ptr::null_mut::<::core::ffi::c_void>();
    php_zend_helpers::ptr_mut_c(a).sz = 0 as size_t;
    php_zend_helpers::ptr_mut_c(a).allocated = 0 as size_t;
    php_zend_helpers::ptr_mut_c(a).used = php_zend_helpers::ptr_mut_c(a).allocated;
    }
}
