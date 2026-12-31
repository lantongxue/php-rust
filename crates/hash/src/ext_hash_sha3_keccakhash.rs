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
pub unsafe fn Keccak_HashInitialize(
    mut instance: *mut Keccak_HashInstance,
    mut rate: ::core::ffi::c_uint,
    mut capacity: ::core::ffi::c_uint,
    mut hashbitlen: ::core::ffi::c_uint,
    mut delimitedSuffix: ::core::ffi::c_uchar,
) -> HashReturn {
    (*instance).initialize(rate, capacity, hashbitlen, delimitedSuffix)
}



