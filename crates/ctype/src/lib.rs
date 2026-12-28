//! PHP ext/ctype (1 translated TU), split out of the main
//! crate into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The module here is the Zend-facing adapter layer and still
//! contains translated unsafe FFI code, quarantined to this
//! crate; native dependency: libc ctype. The string path
//! reads the locale table through `__ctype_b_loc`, which is
//! kept as-is: an ASCII table would change non-C-locale
//! behaviour. The main crate re-exports the module so
//! existing paths keep working and main-line merges stay
//! small.

pub mod ctype_core;
pub mod ext_ctype;
