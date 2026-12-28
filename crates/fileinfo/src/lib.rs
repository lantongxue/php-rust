//! PHP ext/fileinfo (21 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: libmagic (in-tree magic data). `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod ext_fileinfo_fileinfo;
pub mod fileinfo_core;
pub mod ext_fileinfo_libmagic_apprentice;
pub mod ext_fileinfo_libmagic_apptype;
pub mod ext_fileinfo_libmagic_ascmagic;
pub mod ext_fileinfo_libmagic_buffer;
pub mod ext_fileinfo_libmagic_cdf;
pub mod ext_fileinfo_libmagic_cdf_time;
pub mod ext_fileinfo_libmagic_compress;
pub mod ext_fileinfo_libmagic_der;
pub mod ext_fileinfo_libmagic_encoding;
pub mod ext_fileinfo_libmagic_fsmagic;
pub mod ext_fileinfo_libmagic_funcs;
pub mod ext_fileinfo_libmagic_is_csv;
pub mod ext_fileinfo_libmagic_is_json;
pub mod ext_fileinfo_libmagic_is_simh;
pub mod ext_fileinfo_libmagic_is_tar;
pub mod ext_fileinfo_libmagic_magic;
pub mod ext_fileinfo_libmagic_print;
pub mod ext_fileinfo_libmagic_readcdf;
pub mod ext_fileinfo_libmagic_softmagic;
pub mod ext_fileinfo_php_libmagic;
