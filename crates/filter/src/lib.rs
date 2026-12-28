//! PHP ext/filter (4 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: libc only. `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod ext_filter_callback_filter;
pub mod filter_core;
pub mod ext_filter_filter;
pub mod ext_filter_logical_filters;
pub mod ext_filter_sanitizing_filters;
pub mod sanitize_core;
pub mod validate_core;
