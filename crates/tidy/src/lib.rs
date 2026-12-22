//! PHP ext/tidy (1 translated TU), split out of `crates/ext`
//! into its own crate on the pure-Rust line (one extension per
//! crate, mainstream Rust workspace layout).
//!
//! The module here is the Zend-facing adapter layer (module entry,
//! function table, zval conversion) and still contains translated
//! unsafe FFI code, quarantined to this crate; native dependency:
//! libtidy (link still emitted by crates/ext build.rs). `crates/ext` re-exports the module so existing paths
//! (`php_c2rust_ext::ext_tidy_tidy`) keep working and main-line merges
//! stay small.

pub mod ext_tidy_tidy;
