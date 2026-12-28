//! PHP ext/curl (4 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: libcurl (link line still emitted by crates/ext build.rs). `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod curl_core;
pub mod ext_curl_curl_file;
pub mod ext_curl_interface;
pub mod ext_curl_multi;
pub mod ext_curl_share;
