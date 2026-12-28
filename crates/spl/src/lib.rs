//! PHP ext/spl (10 translated TUs), split out of
//! the main crate into its own crate on the pure-Rust line
//! (one extension per crate, mainstream Rust workspace
//! layout).
//!
//! The modules here are the Zend-facing adapter layer and
//! still contain translated unsafe FFI code, quarantined to
//! this crate; native dependency: none. The main crate
//! re-exports the modules so existing paths keep working and
//! main-line merges stay small.

pub mod ext_spl_array;
pub mod ext_spl_directory;
pub mod ext_spl_dllist;
pub mod ext_spl_exceptions;
pub mod ext_spl_fixedarray;
pub mod ext_spl_functions;
pub mod ext_spl_heap;
pub mod ext_spl_iterators;
pub mod ext_spl_observer;
pub mod ext_spl_php_spl;
pub mod spl_core;
