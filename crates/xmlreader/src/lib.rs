//! PHP ext/xmlreader (1 translated TU), split out of `crates/ext`
//! into its own crate on the pure-Rust line (one extension per
//! crate, mainstream Rust workspace layout).
//!
//! The module here is the Zend-facing adapter layer and still
//! contains translated unsafe FFI code, quarantined to this
//! crate; native dependency: libxml2 (link still emitted by crates/ext build.rs). `crates/ext` re-exports the
//! module so existing paths keep working and main-line merges
//! stay small.

pub mod ext_xmlreader_php_xmlreader;
pub mod xmlreader_core;
