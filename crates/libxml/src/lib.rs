//! PHP ext/libxml (3 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: libxml2 (link line still emitted by crates/ext build.rs). `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod ext_libxml_image_svg;
pub mod ext_libxml_libxml;
pub mod ext_libxml_mime_sniff;
pub mod libxml_core;
