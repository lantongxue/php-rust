//! PHP ext/lexbor (19 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: lexbor library (translated in the crates/lexbor family). `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod ext_lexbor_array;
pub mod ext_lexbor_array_obj;
pub mod ext_lexbor_avl;
pub mod ext_lexbor_bst;
pub mod ext_lexbor_conv;
pub mod ext_lexbor_diyfp;
pub mod ext_lexbor_dobject;
pub mod ext_lexbor_dtoa;
pub mod ext_lexbor_hash;
pub mod ext_lexbor_mem;
pub mod ext_lexbor_memory;
pub mod ext_lexbor_mraw;
pub mod ext_lexbor_php_lexbor;
pub mod ext_lexbor_plog;
pub mod ext_lexbor_print;
pub mod ext_lexbor_serialize;
pub mod ext_lexbor_shs;
pub mod ext_lexbor_str;
pub mod ext_lexbor_strtod;
