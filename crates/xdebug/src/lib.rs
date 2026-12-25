//! Round-607 Xdebug 3.5.4-dev translation, chunk 1+2+3: src/lib
//! TUs (xdebug_strndup, trim, normalize_path, set,
//! stripcslashes, crc32, headers, arg, system_utils,
//! cmd_parser, llist, file, timing, str, hash; 2,171 C lines),
//! c2rust-translated against php 8.5 headers with the Linux
//! default config (zlib compression on, control socket on).
//! Own crate at opt-level 0 like crates/apcu. Not yet
//! registered as a module: base/xdebug.c entry, observer and
//! oparray hooks land in later chunks; nothing here is wired
//! into the harness yet, recorded honestly in NOTES.
#![allow(dead_code, non_camel_case_types, non_snake_case,
        non_upper_case_globals, unused_assignments, unused_mut,
        unused_imports, unused_variables, clippy::all)]
pub mod valist;
pub mod deferred;
pub mod ext_xdebug_lib_xdebug_strndup;
pub mod ext_xdebug_lib_trim;
pub mod ext_xdebug_lib_normalize_path;
pub mod ext_xdebug_lib_set;
pub mod ext_xdebug_lib_stripcslashes;
pub mod ext_xdebug_lib_crc32;
pub mod ext_xdebug_lib_headers;
pub mod ext_xdebug_lib_arg;
pub mod ext_xdebug_lib_system_utils;
pub mod ext_xdebug_lib_cmd_parser;
pub mod ext_xdebug_lib_llist;
pub mod ext_xdebug_lib_file;
pub mod ext_xdebug_lib_timing;
pub mod ext_xdebug_lib_str;
pub mod ext_xdebug_lib_hash;
pub mod ext_xdebug_lib_compat;
pub mod ext_xdebug_lib_xml;
pub mod ext_xdebug_lib_maps;
pub mod ext_xdebug_lib_maps_private;
pub mod ext_xdebug_lib_maps_parser;
pub mod ext_xdebug_lib_usefulstuff;
pub mod ext_xdebug_lib_log;
pub mod ext_xdebug_lib_var_export_text;
pub mod ext_xdebug_lib_var_export_line;
pub mod ext_xdebug_lib_var_export_html;
pub mod ext_xdebug_lib_lib;
pub mod ext_xdebug_lib_var;
pub mod ext_xdebug_lib_var_export_xml;
