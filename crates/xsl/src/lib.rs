//! PHP ext/xsl (2 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: libxslt/libexslt + libxml2 (link lines still emitted by crates/ext build.rs). `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod ext_xsl_php_xsl;
pub mod ext_xsl_xsltprocessor;
pub mod xsl_core;
