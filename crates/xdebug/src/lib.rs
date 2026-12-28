//! Round-607..611 Xdebug 3.5.4-dev translation: src/lib (chunks 1-3)
//! plus src/base (base, ctrl_socket, filter) and xdebug.c entry
//! (chunk 4, round 610: module registered, 72 modules).
//! TUs (xdebug_strndup, trim, normalize_path, set,
//! stripcslashes, crc32, headers, arg, system_utils,
//! cmd_parser, llist, file, timing, str, hash; 2,171 C lines),
//! c2rust-translated against php 8.5 headers with the Linux
//! default config (zlib compression on, control socket on).
//! Own crate at opt-level 0 like crates/apcu. Round 610
//! registers the module entry (observer/execute_ex/compile_file
//! hooks from base.c wired in the harness); coverage landed round 612, tracing round 613,
//! profiler+gcstats round 614; debugger chunk 1 round 615
//! and handler_dbgp round 616 complete the debugger
//! submodule; deferred.rs is now an empty shell. See NOTES.
#![allow(dead_code, non_camel_case_types, non_snake_case,
        non_upper_case_globals, unused_assignments, unused_mut,
        unused_imports, unused_variables, clippy::all)]
pub mod xdebug_core;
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
pub mod ext_xdebug_base_base;
pub mod ext_xdebug_base_ctrl_socket;
pub mod ext_xdebug_base_filter;
pub mod ext_xdebug_xdebug;
pub mod ext_xdebug_develop_stack;
pub mod ext_xdebug_develop_develop;
pub mod ext_xdebug_develop_monitor;
pub mod ext_xdebug_develop_php_functions;
pub mod ext_xdebug_develop_superglobals;
pub mod ext_xdebug_coverage_branch_info;
pub mod ext_xdebug_coverage_code_coverage;
pub mod ext_xdebug_tracing_tracing;
pub mod ext_xdebug_tracing_trace_textual;
pub mod ext_xdebug_tracing_trace_html;
pub mod ext_xdebug_tracing_trace_computerized;
pub mod ext_xdebug_tracing_trace_flamegraph;
pub mod ext_xdebug_profiler_profiler;
pub mod ext_xdebug_gcstats_gc_stats;
pub mod ext_xdebug_debugger_com;
pub mod ext_xdebug_debugger_debugger;
pub mod ext_xdebug_debugger_handlers;
pub mod ext_xdebug_debugger_ip_info;
pub mod ext_xdebug_debugger_handler_dbgp;
