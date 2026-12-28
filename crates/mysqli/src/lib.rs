//! PHP ext/mysqli (9 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: libmysqlclient/mysqlnd (in-tree). `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod mysqli_core;
pub mod ext_mysqli_mysqli;
pub mod ext_mysqli_mysqli_api;
pub mod ext_mysqli_mysqli_driver;
pub mod ext_mysqli_mysqli_exception;
pub mod ext_mysqli_mysqli_nonapi;
pub mod ext_mysqli_mysqli_prop;
pub mod ext_mysqli_mysqli_report;
pub mod ext_mysqli_mysqli_result_iterator;
pub mod ext_mysqli_mysqli_warning;
