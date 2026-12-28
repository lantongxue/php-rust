pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type zend_ulong = uint64_t;
pub type zend_string = _zend_string;
pub type _zend_string = php_zend_layout::ZendString;
pub type zend_refcounted_h = _zend_refcounted_h;
pub type _zend_refcounted_h = php_zend_layout::ZendRefcountedH;
pub type C2RustUnnamed = php_zend_layout::GcHeaderU;
#[no_mangle]
pub unsafe extern "C" fn php_safe_bcmp(
    mut a: *const zend_string,
    mut b: *const zend_string,
) -> ::core::ffi::c_int {
    return crate::main_core::safe_bcmp(
        ::core::slice::from_raw_parts(
            &raw const (*a).val as *const ::core::ffi::c_char as *const u8,
            (*a).len,
        ),
        ::core::slice::from_raw_parts(
            &raw const (*b).val as *const ::core::ffi::c_char as *const u8,
            (*b).len,
        ),
    );
}
