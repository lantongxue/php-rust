#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    unused_assignments,
    unused_mut
)]
// Thin ABI adapter: the Keccak hash-instance logic lives in
// the forbid(unsafe_code) hash-algorithms crate (sha3 module);
// these exported symbols keep their C signatures.
pub type size_t = usize;
pub type KeccakWidth1600_SpongeInstance = php_hash_algorithms::sha3::KeccakSponge;
pub type BitSequence = ::core::ffi::c_uchar;
pub type DataLength = size_t;
pub type HashReturn = ::core::ffi::c_uint;
pub const BAD_HASHLEN: HashReturn = 2;
pub const FAIL: HashReturn = 1;
pub const SUCCESS: HashReturn = 0;
pub type Keccak_HashInstance = php_hash_algorithms::sha3::KeccakHashContext;
#[no_mangle]
pub unsafe extern "C" fn Keccak_HashInitialize(
    mut instance: *mut Keccak_HashInstance,
    mut rate: ::core::ffi::c_uint,
    mut capacity: ::core::ffi::c_uint,
    mut hashbitlen: ::core::ffi::c_uint,
    mut delimitedSuffix: ::core::ffi::c_uchar,
) -> HashReturn {
    (*instance).initialize(rate, capacity, hashbitlen, delimitedSuffix)
}
#[no_mangle]
pub unsafe extern "C" fn Keccak_HashUpdate(
    mut instance: *mut Keccak_HashInstance,
    mut data: *const BitSequence,
    mut databitlen: DataLength,
) -> HashReturn {
    let len = databitlen.div_ceil(8);
    let input = if php_zend_type_core::value_is_zero(len) {
        &[]
    } else {
        ::core::slice::from_raw_parts(data, len)
    };
    (*instance).update(input, databitlen)
}
#[no_mangle]
pub unsafe extern "C" fn Keccak_HashFinal(
    mut instance: *mut Keccak_HashInstance,
    mut hashval: *mut BitSequence,
) -> HashReturn {
    let len = ((*instance).fixed_output_length / 8) as usize;
    (*instance).finalize(::core::slice::from_raw_parts_mut(hashval, len))
}
#[no_mangle]
pub unsafe extern "C" fn Keccak_HashSqueeze(
    mut instance: *mut Keccak_HashInstance,
    mut data: *mut BitSequence,
    mut databitlen: DataLength,
) -> HashReturn {
    let len = databitlen.div_ceil(8);
    let output = if php_zend_type_core::value_is_zero(len) {
        &mut []
    } else {
        ::core::slice::from_raw_parts_mut(data, len)
    };
    (*instance).squeeze(output, databitlen)
}
