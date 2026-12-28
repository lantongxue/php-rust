//! PHP ext/hash (22 translated TUs), split out of
//! the main crate into its own crate on the pure-Rust line
//! (one extension per crate, mainstream Rust workspace
//! layout).
//!
//! The modules here are the Zend-facing adapter layer and
//! still contain translated unsafe FFI code, quarantined to
//! this crate; native dependency: none (algorithms in forbid php-hash-algorithms). The main crate
//! re-exports the modules so existing paths keep working and
//! main-line merges stay small.

pub mod ext_hash_adler32;
pub mod hash_core;
pub mod ext_hash_crc32;
pub mod ext_hash_fnv;
pub mod ext_hash_gost;
pub mod ext_hash_hash;
pub mod ext_hash_haval;
pub mod ext_hash_joaat;
pub mod ext_hash_md;
pub mod ext_hash_murmur;
pub mod ext_hash_murmur_pmurhash128;
pub mod ext_hash_ripemd;
pub mod ext_hash_sha;
pub mod ext_hash_sha3;
pub mod ext_hash_sha3_keccakhash;
pub mod ext_hash_sha3_keccakp1600_opt64;
pub mod ext_hash_sha3_keccaksponge;
pub mod ext_hash_sha_ni;
pub mod ext_hash_sha_sse2;
pub mod ext_hash_snefru;
pub mod ext_hash_tiger;
pub mod ext_hash_whirlpool;
pub mod ext_hash_xxhash;
