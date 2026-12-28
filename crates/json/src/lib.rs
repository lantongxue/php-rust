//! PHP ext/json (4 translated TUs), split out of
//! the main crate into its own crate on the pure-Rust line
//! (one extension per crate, mainstream Rust workspace
//! layout).
//!
//! The modules here are the Zend-facing adapter layer and
//! still contain translated unsafe FFI code, quarantined to
//! this crate; native dependency: none (bundled jsond translated). The main crate
//! re-exports the modules so existing paths keep working and
//! main-line merges stay small.

pub mod ext_json;
pub mod json_core;
pub mod ext_json_encoder;
pub mod ext_json_parser;
pub mod ext_json_scanner;
