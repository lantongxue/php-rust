#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
#![feature(raw_ref_op)]
pub type size_t = usize;
pub type UINT8 = ::core::ffi::c_uchar;
pub type UINT64 = ::core::ffi::c_ulonglong;
static KeccakF1600RoundConstants: php_zend_helpers::SyncStatic<[UINT64; 24]> = php_zend_helpers::SyncStatic([
    0x1 as ::core::ffi::c_ulonglong,
    0x8082 as ::core::ffi::c_ulonglong,
    0x800000000000808a as ::core::ffi::c_ulonglong,
    0x8000000080008000 as ::core::ffi::c_ulonglong,
    0x808b as ::core::ffi::c_ulonglong,
    0x80000001 as ::core::ffi::c_ulonglong,
    0x8000000080008081 as ::core::ffi::c_ulonglong,
    0x8000000000008009 as ::core::ffi::c_ulonglong,
    0x8a as ::core::ffi::c_ulonglong,
    0x88 as ::core::ffi::c_ulonglong,
    0x80008009 as ::core::ffi::c_ulonglong,
    0x8000000a as ::core::ffi::c_ulonglong,
    0x8000808b as ::core::ffi::c_ulonglong,
    0x800000000000008b as ::core::ffi::c_ulonglong,
    0x8000000000008089 as ::core::ffi::c_ulonglong,
    0x8000000000008003 as ::core::ffi::c_ulonglong,
    0x8000000000008002 as ::core::ffi::c_ulonglong,
    0x8000000000000080 as ::core::ffi::c_ulonglong,
    0x800a as ::core::ffi::c_ulonglong,
    0x800000008000000a as ::core::ffi::c_ulonglong,
    0x8000000080008081 as ::core::ffi::c_ulonglong,
    0x8000000000008080 as ::core::ffi::c_ulonglong,
    0x80000001 as ::core::ffi::c_ulonglong,
    0x8000000080008008 as ::core::ffi::c_ulonglong,
]);
pub unsafe fn KeccakP1600_Initialize(state: *mut ::core::ffi::c_void) {
    // Initialization never reads potentially uninitialized caller storage.
    let lanes = php_hash_algorithms::keccak::initialized_lanes();
    { state.cast::<[u64; 25]>().write_unaligned(lanes) };
}


pub unsafe fn KeccakP1600_AddBytes(
    state: *mut ::core::ffi::c_void,
    data: *const ::core::ffi::c_uchar,
    offset: ::core::ffi::c_uint,
    length: ::core::ffi::c_uint,
) {
    if php_zend_type_core::value_is_zero(length) || offset > 200 || length > 200 - offset {
        return;
    }
    let len = length as usize;
    // Snapshot both inputs before writing state; the algorithm receives no
    // references into caller-owned storage. Neither address needs alignment.
    let p = state.cast::<[u64; 25]>();
    let mut lanes = { p.read_unaligned() };
    let mut input = [0u8; 200];
    { std::ptr::copy_nonoverlapping(data, input.as_mut_ptr(), len) };
    if php_hash_algorithms::keccak::add_bytes(&mut lanes, offset as usize, &input[..len]) {
        { p.write_unaligned(lanes) };
    }
}


pub unsafe fn KeccakP1600_OverwriteBytes(
    state: *mut ::core::ffi::c_void,
    data: *const ::core::ffi::c_uchar,
    offset: ::core::ffi::c_uint,
    length: ::core::ffi::c_uint,
) {
    if php_zend_type_core::value_is_zero(length) || offset > 200 || length > 200 - offset {
        return;
    }
    let len = length as usize;
    let p = state.cast::<[u64; 25]>();
    let mut input = [0u8; 200];
    { std::ptr::copy_nonoverlapping(data, input.as_mut_ptr(), len) };
    let mut lanes = if length == 200 { [0; 25] } else { { p.read_unaligned() } };
    if php_hash_algorithms::keccak::overwrite_bytes(&mut lanes, offset as usize, &input[..len]) {
        { p.write_unaligned(lanes) };
    }
}

pub unsafe fn KeccakP1600_Permute_Nrounds(
    state: *mut ::core::ffi::c_void,
    rounds: ::core::ffi::c_uint,
) {
    // Keccak-p[1600] defines at most 24 rounds.
    if rounds > 24 {
        return;
    }
    // Callers supply 200 initialized bytes in PHP's lane representation.
    let lane_state = state.cast::<[u64; 25]>();
    let mut lanes = { lane_state.read_unaligned() };
    if php_hash_algorithms::keccak::permute_n_complemented(&mut lanes, rounds as usize) {
        { lane_state.write_unaligned(lanes) };
    }
}




pub unsafe fn KeccakP1600_ExtractBytes(
    state: *const ::core::ffi::c_void,
    data: *mut ::core::ffi::c_uchar,
    offset: ::core::ffi::c_uint,
    length: ::core::ffi::c_uint,
) {
    if php_zend_type_core::value_is_zero(length) || offset > 200 || length > 200 - offset {
        return;
    }
    let len = length as usize;
    // Snapshot first: no shared Rust reference to state survives the write.
    let lanes = { state.cast::<[u64; 25]>().read_unaligned() };
    let mut output = [0u8; 200];
    if php_hash_algorithms::keccak::extract_bytes(&lanes, offset as usize, &mut output[..len]) {
        { std::ptr::copy_nonoverlapping(output.as_ptr(), data, len) };
    }
}


pub unsafe fn KeccakP1600_ExtractAndAddBytes(
    state: *const ::core::ffi::c_void,
    input: *const ::core::ffi::c_uchar,
    output: *mut ::core::ffi::c_uchar,
    offset: ::core::ffi::c_uint,
    length: ::core::ffi::c_uint,
) {
    if php_zend_type_core::value_is_zero(length) || offset > 200 || length > 200 - offset {
        return;
    }
    let len = length as usize;
    // Copy caller buffers independently before writing, including when input
    // and output are the same buffer. No Rust references alias caller memory.
    let lanes = { state.cast::<[u64; 25]>().read_unaligned() };
    let mut bytes = [0u8; 200];
    { std::ptr::copy_nonoverlapping(input, bytes.as_mut_ptr(), len) };
    if php_hash_algorithms::keccak::extract_xor(&lanes, offset as usize, &mut bytes[..len]) {
        { std::ptr::copy_nonoverlapping(bytes.as_ptr(), output, len) };
    }
}

