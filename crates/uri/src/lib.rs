//! PHP ext/uri (5 translated TUs), split out of
//! the main crate into its own crate on the pure-Rust line
//! (one extension per crate, mainstream Rust workspace
//! layout).
//!
//! The modules here are the Zend-facing adapter layer and
//! still contain translated unsafe FFI code, quarantined to
//! this crate; native dependency: uriparser and lexbor url (translated crates). The main crate
//! re-exports the modules so existing paths keep working and
//! main-line merges stay small.

pub mod ext_uri_php_uri;
pub mod ext_uri_php_uri_common;
pub mod ext_uri_uri_parser_php_parse_url;
pub mod ext_uri_uri_parser_rfc3986;
pub mod ext_uri_uri_parser_whatwg;
pub mod uri_core;
