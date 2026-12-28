//! PHP ext/tokenizer (2 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: libc only. `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod tokenizer_core;
pub mod ext_tokenizer_tokenizer;
pub mod ext_tokenizer_tokenizer_data;
