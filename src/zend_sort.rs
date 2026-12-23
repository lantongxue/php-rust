// Pure-Rust line: the sort algorithm lives in the forbid(unsafe_code)
// zend_sort_core as an index-based kernel; this adapter owns the raw
// base pointer/element size and forwards compare/swap callbacks.
pub type size_t = usize;
pub type compare_func_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type swap_func_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ::core::ffi::c_void) -> ()>;

#[no_mangle]
pub unsafe extern "C" fn zend_insert_sort(
    base: *mut ::core::ffi::c_void,
    nmemb: size_t,
    siz: size_t,
    cmp: compare_func_t,
    swp: swap_func_t,
) {
    let cmp_fn = cmp.expect("non-null function pointer");
    let swp_fn = swp.expect("non-null function pointer");
    let at = |i: usize| (base as *mut ::core::ffi::c_char).offset((i * siz) as isize) as *mut ::core::ffi::c_void;
    crate::zend_sort_core::insert_sort(
        0,
        nmemb,
        &mut |a, b| cmp_fn(at(a), at(b)),
        &mut |a, b| swp_fn(at(a), at(b)),
    );
}

#[no_mangle]
pub unsafe extern "C" fn zend_sort(
    base: *mut ::core::ffi::c_void,
    nmemb: size_t,
    siz: size_t,
    cmp: compare_func_t,
    swp: swap_func_t,
) {
    let cmp_fn = cmp.expect("non-null function pointer");
    let swp_fn = swp.expect("non-null function pointer");
    let at = |i: usize| (base as *mut ::core::ffi::c_char).offset((i * siz) as isize) as *mut ::core::ffi::c_void;
    crate::zend_sort_core::sort(
        0,
        nmemb,
        &mut |a, b| cmp_fn(at(a), at(b)),
        &mut |a, b| swp_fn(at(a), at(b)),
    );
}
