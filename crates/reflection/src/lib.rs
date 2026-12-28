//! PHP ext/reflection (1 translated TU), split out of
//! the main crate into its own crate on the pure-Rust line
//! (one extension per crate, mainstream Rust workspace
//! layout).
//!
//! The modules here are the Zend-facing adapter layer and
//! still contain translated unsafe FFI code, quarantined to
//! this crate; native dependency: none. The main crate
//! re-exports the modules so existing paths keep working and
//! main-line merges stay small.

pub mod reflection_core;
pub mod ext_reflection;
