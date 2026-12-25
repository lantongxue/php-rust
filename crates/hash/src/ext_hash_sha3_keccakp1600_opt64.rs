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
static mut KeccakF1600RoundConstants: [UINT64; 24] = [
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
];
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_Initialize(state: *mut ::core::ffi::c_void) {
    // Initialization never reads potentially uninitialized caller storage.
    let lanes = php_hash_algorithms::keccak::initialized_lanes();
    unsafe { state.cast::<[u64; 25]>().write_unaligned(lanes) };
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_AddBytesInLane(
    state: *mut ::core::ffi::c_void,
    lanePosition: ::core::ffi::c_uint,
    data: *const ::core::ffi::c_uchar,
    offset: ::core::ffi::c_uint,
    length: ::core::ffi::c_uint,
) {
    if lanePosition >= 25 || offset > 8 || length > 8 - offset {
        return;
    }
    unsafe { KeccakP1600_AddBytes(state, data, 8 * lanePosition + offset, length) };
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_AddLanes(
    state: *mut ::core::ffi::c_void,
    data: *const ::core::ffi::c_uchar,
    laneCount: ::core::ffi::c_uint,
) {
    if laneCount <= 25 {
        unsafe { KeccakP1600_AddBytes(state, data, 0, 8 * laneCount) };
    }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_AddBytes(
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
    let mut lanes = unsafe { p.read_unaligned() };
    let mut input = [0u8; 200];
    unsafe { std::ptr::copy_nonoverlapping(data, input.as_mut_ptr(), len) };
    if php_hash_algorithms::keccak::add_bytes(&mut lanes, offset as usize, &input[..len]) {
        unsafe { p.write_unaligned(lanes) };
    }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_OverwriteBytesInLane(
    state: *mut ::core::ffi::c_void,
    lanePosition: ::core::ffi::c_uint,
    data: *const ::core::ffi::c_uchar,
    offset: ::core::ffi::c_uint,
    length: ::core::ffi::c_uint,
) {
    if lanePosition >= 25 || offset > 8 || length > 8 - offset {
        return;
    }
    unsafe { KeccakP1600_OverwriteBytes(state, data, 8 * lanePosition + offset, length) };
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_OverwriteLanes(
    state: *mut ::core::ffi::c_void,
    data: *const ::core::ffi::c_uchar,
    laneCount: ::core::ffi::c_uint,
) {
    if laneCount <= 25 {
        unsafe { KeccakP1600_OverwriteBytes(state, data, 0, 8 * laneCount) };
    }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_OverwriteBytes(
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
    unsafe { std::ptr::copy_nonoverlapping(data, input.as_mut_ptr(), len) };
    let mut lanes = if length == 200 { [0; 25] } else { unsafe { p.read_unaligned() } };
    if php_hash_algorithms::keccak::overwrite_bytes(&mut lanes, offset as usize, &input[..len]) {
        unsafe { p.write_unaligned(lanes) };
    }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_OverwriteWithZeroes(
    state: *mut ::core::ffi::c_void,
    byteCount: ::core::ffi::c_uint,
) {
    if php_zend_type_core::value_is_zero(byteCount) || byteCount > 200 {
        return;
    }
    if byteCount == 200 {
        unsafe { KeccakP1600_Initialize(state) };
        return;
    }
    let p = state.cast::<[u64; 25]>();
    let mut lanes = unsafe { p.read_unaligned() };
    if php_hash_algorithms::keccak::zero_prefix(&mut lanes, byteCount as usize) {
        unsafe { p.write_unaligned(lanes) };
    }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_Permute_Nrounds(
    state: *mut ::core::ffi::c_void,
    rounds: ::core::ffi::c_uint,
) {
    // Keccak-p[1600] defines at most 24 rounds.
    if rounds > 24 {
        return;
    }
    // Callers supply 200 initialized bytes in PHP's lane representation.
    let lane_state = state.cast::<[u64; 25]>();
    let mut lanes = unsafe { lane_state.read_unaligned() };
    if php_hash_algorithms::keccak::permute_n_complemented(&mut lanes, rounds as usize) {
        unsafe { lane_state.write_unaligned(lanes) };
    }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_Permute_24rounds(state: *mut ::core::ffi::c_void) {
    // The callers provide 200 initialized bytes in the PHP lane representation.
    let lane_state = state.cast::<[u64; 25]>();
    let mut lanes = unsafe { lane_state.read_unaligned() };
    php_hash_algorithms::keccak::permute_complemented(&mut lanes);
    unsafe { lane_state.write_unaligned(lanes); }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_Permute_12rounds(state: *mut ::core::ffi::c_void) {
    // Use the same checked adapter and the final twelve round constants.
    unsafe { KeccakP1600_Permute_Nrounds(state, 12) };
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_ExtractBytesInLane(
    state: *const ::core::ffi::c_void,
    lanePosition: ::core::ffi::c_uint,
    data: *mut ::core::ffi::c_uchar,
    offset: ::core::ffi::c_uint,
    length: ::core::ffi::c_uint,
) {
    if lanePosition >= 25 || offset > 8 || length > 8 - offset {
        return;
    }
    unsafe { KeccakP1600_ExtractBytes(state, data, 8 * lanePosition + offset, length) };
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_ExtractLanes(
    state: *const ::core::ffi::c_void,
    data: *mut ::core::ffi::c_uchar,
    laneCount: ::core::ffi::c_uint,
) {
    if laneCount <= 25 {
        unsafe { KeccakP1600_ExtractBytes(state, data, 0, 8 * laneCount) };
    }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_ExtractBytes(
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
    let lanes = unsafe { state.cast::<[u64; 25]>().read_unaligned() };
    let mut output = [0u8; 200];
    if php_hash_algorithms::keccak::extract_bytes(&lanes, offset as usize, &mut output[..len]) {
        unsafe { std::ptr::copy_nonoverlapping(output.as_ptr(), data, len) };
    }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_ExtractAndAddBytesInLane(
    state: *const ::core::ffi::c_void,
    lanePosition: ::core::ffi::c_uint,
    input: *const ::core::ffi::c_uchar,
    output: *mut ::core::ffi::c_uchar,
    offset: ::core::ffi::c_uint,
    length: ::core::ffi::c_uint,
) {
    if lanePosition >= 25 || offset > 8 || length > 8 - offset {
        return;
    }
    unsafe { KeccakP1600_ExtractAndAddBytes(state, input, output, 8 * lanePosition + offset, length) };
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_ExtractAndAddLanes(
    state: *const ::core::ffi::c_void,
    input: *const ::core::ffi::c_uchar,
    output: *mut ::core::ffi::c_uchar,
    laneCount: ::core::ffi::c_uint,
) {
    if laneCount <= 25 {
        unsafe { KeccakP1600_ExtractAndAddBytes(state, input, output, 0, 8 * laneCount) };
    }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakP1600_ExtractAndAddBytes(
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
    let lanes = unsafe { state.cast::<[u64; 25]>().read_unaligned() };
    let mut bytes = [0u8; 200];
    unsafe { std::ptr::copy_nonoverlapping(input, bytes.as_mut_ptr(), len) };
    if php_hash_algorithms::keccak::extract_xor(&lanes, offset as usize, &mut bytes[..len]) {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), output, len) };
    }
}
#[no_mangle]
pub unsafe extern "C" fn KeccakF1600_FastLoop_Absorb(
    state: *mut ::core::ffi::c_void,
    lane_count: ::core::ffi::c_uint,
    data: *const ::core::ffi::c_uchar,
    data_len: size_t,
) -> size_t {
    let lane_count = lane_count as usize;
    if !(1..=25).contains(&lane_count) || data_len < lane_count * 8
        || data_len > isize::MAX as usize || php_zend_type_core::ptr_is_absent(data.is_null())
    {
        return 0;
    }
    // Keep the complemented state layout and borrow only the caller's input.
    let lane_state = state.cast::<[u64; 25]>();
    let mut lanes = unsafe { lane_state.read_unaligned() };
    let input = unsafe { ::core::slice::from_raw_parts(data, data_len) };
    let consumed = php_hash_algorithms::keccak::absorb_complemented(&mut lanes, lane_count, input);
    unsafe { lane_state.write_unaligned(lanes); }
    consumed
}
