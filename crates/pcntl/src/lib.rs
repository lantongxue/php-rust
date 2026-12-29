//! PHP ext/pcntl (2 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: libc only. `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod pcntl_core;
pub mod ext_pcntl_pcntl;
pub mod ext_pcntl_php_signal;
