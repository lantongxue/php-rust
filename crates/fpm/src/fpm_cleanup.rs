// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
extern "C" {
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn _safe_erealloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn _safe_realloc(
        ptr: *mut ::core::ffi::c_void,
        nmemb: size_t,
        size: size_t,
        offset: size_t,
    ) -> *mut ::core::ffi::c_void;
}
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
    pub cleanup: Option<
        unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_void) -> (),
    >,
    pub arg: *mut ::core::ffi::c_void,
}
static mut cleanups: fpm_array_s = fpm_array_s {
    data: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    sz: ::core::mem::size_of::<cleanup_s>() as size_t,
    used: 0,
    allocated: 0,
};
#[no_mangle]
pub unsafe extern "C" fn fpm_cleanup_add(
    mut type_0: ::core::ffi::c_int,
    mut cleanup: Option<
        unsafe extern "C" fn(::core::ffi::c_int, *mut ::core::ffi::c_void) -> (),
    >,
    mut arg: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut c: *mut cleanup_s = ::core::ptr::null_mut::<cleanup_s>();
    c = fpm_array_push(&raw mut cleanups) as *mut cleanup_s;
    if php_zend_type_core::ptr_is_absent(c.is_null()) {
        return -(1 as ::core::ffi::c_int);
    }
    (*c).type_0 = type_0;
    (*c).cleanup = cleanup;
    (*c).arg = arg;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn fpm_cleanups_run(mut type_0: ::core::ffi::c_int) {
    let mut c: *mut cleanup_s = fpm_array_item_last(&raw mut cleanups) as *mut cleanup_s;
    let mut cl: ::core::ffi::c_int = cleanups.used as ::core::ffi::c_int;
    loop {
        let fresh0 = cl;
        cl = cl - 1;
        if !(php_zend_type_core::value_is_nonzero(fresh0)) {
            break;
        }
        if (*c).type_0 & type_0 != 0 {
            (*c).cleanup.expect("non-null function pointer")(type_0, (*c).arg);
        }
        c = c.offset(-1);
    }
    fpm_array_free(&raw mut cleanups);
}
#[inline]
unsafe extern "C" fn fpm_array_item(
    mut a: *mut fpm_array_s,
    mut n: ::core::ffi::c_uint,
) -> *mut ::core::ffi::c_void {
    let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    ret = ((*a).data as *mut ::core::ffi::c_char)
        .offset((*a).sz.wrapping_mul(n as size_t) as isize);
    return ret as *mut ::core::ffi::c_void;
}
#[inline]
unsafe extern "C" fn fpm_array_item_last(
    mut a: *mut fpm_array_s,
) -> *mut ::core::ffi::c_void {
    return fpm_array_item(a, (*a).used.wrapping_sub(1 as size_t) as ::core::ffi::c_uint);
}
#[inline]
unsafe extern "C" fn fpm_array_push(
    mut a: *mut fpm_array_s,
) -> *mut ::core::ffi::c_void {
    let mut ret: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if (*a).used == (*a).allocated {
        let mut new_allocated: size_t = if php_zend_type_core::value_is_nonzero((*a).allocated) {
            (*a).allocated.wrapping_mul(2 as size_t)
        } else {
            20 as size_t
        };
        let mut new_ptr: *mut ::core::ffi::c_void = if 1 as ::core::ffi::c_int != 0 {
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
#[inline]
unsafe extern "C" fn fpm_array_free(mut a: *mut fpm_array_s) {
    free((*a).data);
    (*a).data = ::core::ptr::null_mut::<::core::ffi::c_void>();
    (*a).sz = 0 as size_t;
    (*a).allocated = 0 as size_t;
    (*a).used = (*a).allocated;
}
