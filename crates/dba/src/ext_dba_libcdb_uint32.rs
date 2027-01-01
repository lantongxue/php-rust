pub type uint32 = ::core::ffi::c_uint;
pub fn uint32_pack(
    mut out: *mut ::core::ffi::c_char,
    mut in_0: uint32,
) {
    unsafe {
    let bytes = crate::dba_core::pack_le(in_0);
    let mut i = 0;
    while i < 4 {
        *out.offset(i as isize) = bytes[i] as ::core::ffi::c_char;
        i += 1;
    }
    }
}
pub fn uint32_unpack(
    mut in_0: *const ::core::ffi::c_char,
    mut out: *mut uint32,
) {
    unsafe {
    *out = crate::dba_core::unpack_le([
        *in_0.offset(0) as ::core::ffi::c_uchar,
        *in_0.offset(1) as ::core::ffi::c_uchar,
        *in_0.offset(2) as ::core::ffi::c_uchar,
        *in_0.offset(3) as ::core::ffi::c_uchar,
    ]);
    }
}
