//! PHP ext/sysvshm (1 translated TU), split out of `crates/ext`
//! into its own crate on the pure-Rust line (one extension per
//! crate). Zend-facing adapter over libc SysV IPC; still contains
//! translated unsafe FFI code, quarantined to this crate.
//! `crates/ext` re-exports the module so existing paths keep
//! working and main-line merges stay small.

pub mod ext_sysvshm_sysvshm;
