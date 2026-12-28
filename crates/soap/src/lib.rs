//! PHP ext/soap (7 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: libxml2. `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod ext_soap_php_encoding;
pub mod soap_core;
pub mod ext_soap_php_http;
pub mod ext_soap_php_packet_soap;
pub mod ext_soap_php_schema;
pub mod ext_soap_php_sdl;
pub mod ext_soap_php_xml;
pub mod ext_soap_soap;
