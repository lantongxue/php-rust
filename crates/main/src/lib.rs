//! PHP main/ (29 translated TUs), split out of the main
//! crate into its own crate on the pure-Rust line (mainstream
//! Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and
//! still contain translated unsafe FFI code, quarantined to
//! this crate; native dependency: none (libc only).
//! `crate::zend_API::VaListImpl` resolves to the local valist
//! copy; sapi_globals.get()/sapi_module.get() to extern declarations of
//! the main crate's #[no_mangle] statics. The main crate
//! re-exports the modules so existing paths keep working and
//! main-line merges stay small.

pub mod valist;
pub mod main_core;
pub mod zend_alloc_shim_generated;
pub mod zend_API {
    pub use crate::valist::VaListImpl;
}

pub mod main_content_types;
pub mod main_fastcgi;
pub mod main_fopen_wrappers;
pub mod main_getopt;
pub mod main_main;
pub mod main_network;
pub mod main_open_temporary_file;
pub mod main_output;
pub mod main_php_glob;
pub mod main_php_ini;
pub mod main_php_syslog;
pub mod main_printf;
pub mod main_rfc1867;
pub mod main_safe_bcmp;
pub mod main_sapi;
pub mod main_snprintf;
pub mod main_spprintf;
pub mod main_streams;
pub mod main_streams_cast;
pub mod main_streams_filter;
pub mod main_streams_glob_wrapper;
pub mod main_streams_memory;
pub mod main_streams_mmap;
pub mod main_streams_plain_wrapper;
pub mod main_streams_transports;
pub mod main_streams_userspace;
pub mod main_streams_xp_socket;
pub mod main_ticks;
pub mod main_variables;
