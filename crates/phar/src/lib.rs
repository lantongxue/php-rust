//! PHP ext/phar (9 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: none (in-process archive). `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod ext_phar_dirstream;
pub mod phar_core;
pub mod ext_phar_func_interceptors;
pub mod ext_phar_phar;
pub mod ext_phar_phar_object;
pub mod ext_phar_phar_path_check;
pub mod ext_phar_stream;
pub mod ext_phar_tar;
pub mod ext_phar_util;
pub mod ext_phar_zip;
