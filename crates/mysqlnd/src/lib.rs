//! PHP ext/mysqlnd (22 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: none (in-tree MySQL native driver). `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod ext_mysqlnd_mysqlnd_alloc;
pub mod mysqlnd_core;
pub mod ext_mysqlnd_mysqlnd_auth;
pub mod ext_mysqlnd_mysqlnd_block_alloc;
pub mod ext_mysqlnd_mysqlnd_charset;
pub mod ext_mysqlnd_mysqlnd_commands;
pub mod ext_mysqlnd_mysqlnd_connection;
pub mod ext_mysqlnd_mysqlnd_debug;
pub mod ext_mysqlnd_mysqlnd_driver;
pub mod ext_mysqlnd_mysqlnd_ext_plugin;
pub mod ext_mysqlnd_mysqlnd_loaddata;
pub mod ext_mysqlnd_mysqlnd_plugin;
pub mod ext_mysqlnd_mysqlnd_protocol_frame_codec;
pub mod ext_mysqlnd_mysqlnd_ps;
pub mod ext_mysqlnd_mysqlnd_ps_codec;
pub mod ext_mysqlnd_mysqlnd_read_buffer;
pub mod ext_mysqlnd_mysqlnd_result;
pub mod ext_mysqlnd_mysqlnd_result_meta;
pub mod ext_mysqlnd_mysqlnd_reverse_api;
pub mod ext_mysqlnd_mysqlnd_statistics;
pub mod ext_mysqlnd_mysqlnd_vio;
pub mod ext_mysqlnd_mysqlnd_wireprotocol;
pub mod ext_mysqlnd_php_mysqlnd;
