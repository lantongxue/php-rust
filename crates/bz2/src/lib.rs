//! PHP ext/bz2 (2 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer (module
//! entry, function table, zval conversion) and still contain
//! translated unsafe FFI code, quarantined to this crate; native
//! dependency: libbz2 (link still emitted by crates/ext build.rs). `crates/ext` re-exports the modules so
//! existing paths keep working and main-line merges stay small.

pub mod bz2_core;
pub mod ext_bz2_bz2;
pub mod ext_bz2_bz2_filter;
