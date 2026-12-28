//! PHP ext/zlib (3 translated TUs + the gzip_reader helper only
//! zlib uses), split out of `crates/ext` into its own crate on
//! the pure-Rust line (one extension per crate, mainstream Rust
//! workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: zlib-rs via crates/ext.
//! `crates/ext` re-exports the modules so existing paths keep
//! working and main-line merges stay small.

pub mod ext_zlib_zlib;
pub mod zlib_core;
pub mod ext_zlib_zlib_filter;
pub mod ext_zlib_zlib_fopen_wrapper;
pub mod gzip_reader;
