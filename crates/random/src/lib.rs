//! PHP ext/random (10 translated TUs), split out of
//! the main crate into its own crate on the pure-Rust line
//! (one extension per crate, mainstream Rust workspace
//! layout).
//!
//! The modules here are the Zend-facing adapter layer and
//! still contain translated unsafe FFI code, quarantined to
//! this crate; native dependency: none (random-algorithms safe crate exists). The main crate
//! re-exports the modules so existing paths keep working and
//! main-line merges stay small.

pub mod ext_random_csprng;
pub mod ext_random_engine_mt19937;
pub mod ext_random_engine_pcgoneseq128xslrr64;
pub mod ext_random_engine_secure;
pub mod ext_random_engine_user;
pub mod ext_random_engine_xoshiro256starstar;
pub mod ext_random_gammasection;
pub mod ext_random_random;
pub mod ext_random_randomizer;
pub mod ext_random_zend_utils;
pub mod random_core;
