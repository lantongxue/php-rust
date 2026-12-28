//! PHP ext/ffi (2 translated TUs + the f128 helper only ffi
//! uses), split out of `crates/ext` into its own crate on the
//! pure-Rust line (one extension per crate, mainstream Rust
//! workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: libffi (link line still emitted by
//! crates/ext build.rs). `crates/ext` re-exports the modules so
//! existing paths keep working and main-line merges stay small.

pub mod ffi_core;
pub mod ext_ffi_ffi;
pub mod ext_ffi_ffi_parser;
pub mod f128;
