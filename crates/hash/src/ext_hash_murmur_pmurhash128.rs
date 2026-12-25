#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
// Thin FFI adapters over the safe kernels in
// php_hash_algorithms::murmur128 (forbid(unsafe_code) crate).
// The h/carry lane layout and the buffered-byte count in the low
// nibble of the last carry lane are preserved exactly, so hash
// contexts and their serialization are unchanged.
pub type __uint8_t = u8;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;

#[no_mangle]
pub unsafe extern "C" fn PMurHash128x86_Result(
    ph: *const uint32_t,
    pcarry: *const uint32_t,
    total_length: uint32_t,
    out: *mut uint32_t,
) {
    let h = &*(ph as *const [uint32_t; 4]);
    let carry = &*(pcarry as *const [uint32_t; 4]);
    let result = php_hash_algorithms::murmur128::result_x86(h, carry, total_length);
    ::core::ptr::copy_nonoverlapping(result.as_ptr(), out, 4);
}

#[no_mangle]
pub unsafe extern "C" fn PMurHash128x86_Process(
    ph: *mut uint32_t,
    pcarry: *mut uint32_t,
    key: *const ::core::ffi::c_void,
    len: ::core::ffi::c_int,
) {
    let h = &mut *(ph as *mut [uint32_t; 4]);
    let carry = &mut *(pcarry as *mut [uint32_t; 4]);
    let input = if php_zend_type_core::value_is_nonpositive(len) {
        &[]
    } else {
        ::core::slice::from_raw_parts(key as *const u8, len as usize)
    };
    php_hash_algorithms::murmur128::process_x86(h, carry, input);
}

#[no_mangle]
pub unsafe extern "C" fn PMurHash128x86(
    key: *const ::core::ffi::c_void,
    len: ::core::ffi::c_int,
    seed: uint32_t,
    out: *mut ::core::ffi::c_void,
) {
    let mut carry = [0 as uint32_t; 4];
    let mut h = [seed; 4];
    PMurHash128x86_Process(h.as_mut_ptr(), carry.as_mut_ptr(), key, len);
    PMurHash128x86_Result(h.as_ptr(), carry.as_ptr(), len as uint32_t, out as *mut uint32_t);
}

#[no_mangle]
pub unsafe extern "C" fn PMurHash128x64_Result(
    ph: *const uint64_t,
    pcarry: *const uint64_t,
    total_length: uint32_t,
    out: *mut uint64_t,
) {
    let h = &*(ph as *const [uint64_t; 2]);
    let carry = &*(pcarry as *const [uint64_t; 2]);
    let result = php_hash_algorithms::murmur128::result_x64(h, carry, total_length);
    ::core::ptr::copy_nonoverlapping(result.as_ptr(), out, 2);
}

#[no_mangle]
pub unsafe extern "C" fn PMurHash128x64_Process(
    ph: *mut uint64_t,
    pcarry: *mut uint64_t,
    key: *const ::core::ffi::c_void,
    len: ::core::ffi::c_int,
) {
    let h = &mut *(ph as *mut [uint64_t; 2]);
    let carry = &mut *(pcarry as *mut [uint64_t; 2]);
    let input = if php_zend_type_core::value_is_nonpositive(len) {
        &[]
    } else {
        ::core::slice::from_raw_parts(key as *const u8, len as usize)
    };
    php_hash_algorithms::murmur128::process_x64(h, carry, input);
}

#[no_mangle]
pub unsafe extern "C" fn PMurHash128x64(
    key: *const ::core::ffi::c_void,
    len: ::core::ffi::c_int,
    seed: uint32_t,
    out: *mut ::core::ffi::c_void,
) {
    let mut carry = [0 as uint64_t; 2];
    let mut h = [seed as uint64_t; 2];
    PMurHash128x64_Process(h.as_mut_ptr(), carry.as_mut_ptr(), key, len);
    PMurHash128x64_Result(h.as_ptr(), carry.as_ptr(), len as uint32_t, out as *mut uint64_t);
}
