// Round 551: sapi/fpm TU translated mechanically with
// c2rust (see NOTES.md); one of 29 modules of crates/fpm,
// linked into the php-fpm bin target. Engine/PHP symbols resolve
// from the main crate at link time, as in the C build.
extern "C" {
    fn fpm_trace_get_long(
        addr: ::core::ffi::c_long,
        data: *mut ::core::ffi::c_long,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub const SIZEOF_LONG: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn fpm_trace_get_strz(
    mut buf: *mut ::core::ffi::c_char,
    mut sz: size_t,
    mut addr: ::core::ffi::c_long,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_long = addr;
    let mut lc: *mut ::core::ffi::c_char = &raw mut l as *mut ::core::ffi::c_char;
    i = (l % SIZEOF_LONG as ::core::ffi::c_long) as ::core::ffi::c_int;
    l -= i as ::core::ffi::c_long;
    addr = l;
    loop {
        if 0 as ::core::ffi::c_int > fpm_trace_get_long(addr, &raw mut l) {
            return -(1 as ::core::ffi::c_int);
        }
        while i < SIZEOF_LONG {
            sz = sz.wrapping_sub(1);
            if php_zend_type_core::value_is_nonzero(sz) && php_zend_type_core::value_is_nonzero(*lc.offset(i as isize) as ::core::ffi::c_int) {
                let fresh0 = buf;
                buf = buf.offset(1);
                *fresh0 = *lc.offset(i as isize);
                i += 1;
            } else {
                *buf = '\0' as i32 as ::core::ffi::c_char;
                return 0 as ::core::ffi::c_int;
            }
        }
        i = 0 as ::core::ffi::c_int;
        addr += SIZEOF_LONG as ::core::ffi::c_long;
    };
}
