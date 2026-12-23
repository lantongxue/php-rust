pub type uint32 = ::core::ffi::c_uint;
#[no_mangle]
pub unsafe extern "C" fn uint32_pack(
    mut out: *mut ::core::ffi::c_char,
    mut in_0: uint32,
) {
    *out.offset(0 as ::core::ffi::c_int as isize) = (in_0 & 0xff as uint32)
        as ::core::ffi::c_char;
    in_0 >>= 8 as ::core::ffi::c_int;
    *out.offset(1 as ::core::ffi::c_int as isize) = (in_0 & 0xff as uint32)
        as ::core::ffi::c_char;
    in_0 >>= 8 as ::core::ffi::c_int;
    *out.offset(2 as ::core::ffi::c_int as isize) = (in_0 & 0xff as uint32)
        as ::core::ffi::c_char;
    in_0 >>= 8 as ::core::ffi::c_int;
    *out.offset(3 as ::core::ffi::c_int as isize) = (in_0 & 0xff as uint32)
        as ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn uint32_unpack(
    mut in_0: *const ::core::ffi::c_char,
    mut out: *mut uint32,
) {
    *out = (*in_0.offset(3 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
        as uint32) << 24 as ::core::ffi::c_int
        | (*in_0.offset(2 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as uint32) << 16 as ::core::ffi::c_int
        | (*in_0.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as uint32) << 8 as ::core::ffi::c_int
        | *in_0.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as uint32;
}
