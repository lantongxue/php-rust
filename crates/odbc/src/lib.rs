//! PHP ext/odbc (2 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: unixODBC libodbc (link line still emitted by crates/ext build.rs). `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod ext_odbc_odbc_utils;
pub mod main_php_odbc_utils; // pure-Rust line: odbc connstr helper, moved from crates/ext (round 11)
pub mod ext_odbc_php_odbc;
