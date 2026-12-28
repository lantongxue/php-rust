//! PHP ext/session (5 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: none (in-process session handlers). `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod ext_session_mod_files;
pub mod session_core;
pub mod ext_session_mod_mm;
pub mod ext_session_mod_user;
pub mod ext_session_mod_user_class;
pub mod ext_session_session;
