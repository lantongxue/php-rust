//! Mechanical translation of php-src (PHP 8.5.14-dev) into Rust.
//!
//! Modules are translated in dependency order with c2rust (0.22.1) and fixed
//! up by hand; see NOTES.md for the pipeline, the `-D__builtin_assume(x)=`
//! workaround, and the per-module status. The translated code is unsafe
//! C-style Rust by design — it is a mechanical translation, not an idiomatic
//! rewrite.
//!
//! Layout:
//! - `zend_string` — translated `Zend/zend_string.c` (+ headers)
//! - `zend_hash` — translated `Zend/zend_hash.c` (+ headers)
//! - `zend_alloc` — translated `Zend/zend_alloc.c` (+ headers); replaces
//!   the malloc shims in `zend_alloc_shim` with the real Zend MM
//! - `zend_alloc_shim` — temporary Rust implementations of the symbols the
//!   translated modules still expect from not-yet-translated TUs
//!   (`Zend/zend_alloc.c`, `Zend/zend_variables.c`, `Zend/zend_operators.c`,
//!   `Zend/zend_call_stack.c`, `Zend/zend_execute_API.c`). Each shim is
//!   faithful to the C original where the semantics are simple, and clearly
//!   marked where it is only a stub. These shims are replaced one by one as
//!   the real modules are translated.
#![allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    dead_code,
    clippy::all
)]

pub mod zend;
pub mod ext_date;
pub mod ext_date_lib_astro;
pub mod ext_date_lib_dow;
pub mod ext_date_lib_interval;
pub mod ext_date_lib_parse_date_core;
pub mod ext_date_lib_parse_date_scan_a;
pub mod ext_date_lib_parse_date_scan_b;
pub mod ext_date_lib_parse_iso_intervals;
pub mod ext_date_lib_parse_posix;
pub mod ext_date_lib_parse_tz;
pub mod ext_date_lib_timelib;
pub mod ext_date_lib_tm2unixtime;
pub mod ext_date_lib_unixtime2tm;
pub mod zend_API;
pub mod zend_ast;
pub mod zend_alloc;
pub mod zend_compile;
pub mod zend_execute;
pub mod zend_language_parser;
pub mod zend_language_scanner;
pub mod zend_ini_parser;
pub mod zend_ini_scanner;
pub mod zend_list;
pub mod zend_stream;
pub mod zend_stack;
pub mod zend_ptr_stack;
pub mod zend_llist;
pub mod zend_lazy_objects;
pub mod zend_fibers;
pub mod zend_weakrefs;
pub mod zend_constants;
pub mod zend_attributes;
pub mod zend_opcode;
pub mod zend_observer;
pub mod zend_interfaces;
pub mod zend_inheritance;
pub mod zend_extensions;
pub mod zend_builtin_functions;
pub mod zend_closures;
pub mod zend_cpuinfo;
pub mod zend_default_classes;
pub mod zend_enum;
pub mod zend_gdb;
pub mod zend_generators;
pub mod zend_hrtime;
pub mod zend_ini;
pub mod zend_iterators;
pub mod zend_virtual_cwd;
pub mod zend_property_hooks;
pub mod zend_vm_opcodes;
pub mod ext_standard_array;
pub mod ext_standard_basic_functions;
pub mod ext_standard_file;
pub mod ext_standard_var;
pub mod ext_standard_dir;
pub mod ext_standard_math;
pub mod zend_sort;
pub mod zend_call_stack;
pub mod zend_smart_str;
pub mod zend_multibyte;
pub mod zend_highlight;
pub mod zend_signal;
pub mod ext_standard_string;
pub mod main_streams;
pub mod main_streams_plain_wrapper;
pub mod main_fopen_wrappers;
pub mod ext_standard_filestat;
pub mod main_streams_transports;
pub mod main_streams_filter;
pub mod main_streams_cast;
pub mod main_streams_glob_wrapper;
pub mod main_streams_mmap;
pub mod main_snprintf;
pub mod main_safe_bcmp;
pub mod main_spprintf;
pub mod main_printf;
pub mod ext_standard_var_unserializer;
pub mod main_php_glob;
pub mod main_content_types;
pub mod main_main;
pub mod main_php_ini;
pub mod main_ticks;
pub mod main_streams_userspace;
pub mod main_output;
pub mod zend_optimizer;
pub mod nop_removal;
pub mod zend_call_graph;
pub mod zend_dfg;
pub mod pass1;
pub mod optimize_func_calls;
pub mod escape_analysis;
pub mod compact_vars;
pub mod optimize_temp_vars_5;
pub mod pass3;
pub mod zend_func_info;
pub mod scdf;
pub mod dce;
pub mod compact_literals;
pub mod zend_cfg;
pub mod zend_dump;
pub mod dfa_pass;
pub mod zend_ssa;
pub mod block_pass;
pub mod sccp;
pub mod zend_inference;
pub mod main_streams_memory;
pub mod main_streams_xp_socket;
pub mod main_network;
pub mod ext_standard_php_fopen_wrapper;
pub mod ext_standard_http_fopen_wrapper;
pub mod ext_standard_ftp_fopen_wrapper;
pub mod ext_standard_md5;
pub mod ext_standard_sha1;
pub mod ext_standard_crc32;
pub mod ext_standard_credits;
pub mod ext_standard_css;
pub mod ext_standard_crc32_x86;
pub mod ext_standard_url;
pub mod ext_standard_pack;
pub mod ext_standard_base64;
pub mod ext_standard_browscap;
pub mod ext_standard_dns;
pub mod ext_standard_exec;
pub mod ext_standard_html;
pub mod ext_standard_http;
pub mod ext_standard_info;
pub mod ext_standard_password;
pub mod ext_standard_proc_open;
pub mod ext_standard_scanf;
pub mod ext_standard_formatted_print;
pub mod ext_standard_fsock;
pub mod ext_standard_net;
pub mod ext_standard_assert;
pub mod ext_standard_datetime;
pub mod ext_standard_ftok;
pub mod ext_standard_link;
pub mod ext_standard_quot_print;
pub mod ext_standard_uuencode;
pub mod ext_standard_soundex;
pub mod ext_standard_metaphone;
pub mod ext_standard_levenshtein;
pub mod main_open_temporary_file;
pub mod main_variables;
pub mod main_rfc1867;
pub mod main_php_syslog;
pub mod main_getopt;
pub mod ext_standard_libavifinfo_avifinfo;
pub mod ext_standard_strnatcmp;
pub mod ext_standard_syslog;
pub mod ext_standard_dl;
pub mod ext_standard_head;
pub mod ext_standard_pageinfo;
pub mod ext_standard_flock_compat;
pub mod ext_standard_hrtime;
pub mod ext_standard_incomplete_class;
pub mod ext_standard_iptc;
pub mod ext_standard_filters;
pub mod ext_standard_user_filters;
pub mod ext_standard_mail;
pub mod ext_standard_image;
pub mod ext_standard_url_scanner_ex;
pub mod ext_standard_versioning;
pub mod ext_standard_uniqid;
pub mod ext_standard_microtime;
pub mod zend_system_id;
pub mod ext_uri_php_uri;
pub mod ext_uri_php_uri_common;
pub mod ext_uri_uri_parser_php_parse_url;
pub mod ext_uri_uri_parser_rfc3986;
pub mod ext_uri_uri_parser_whatwg;
pub mod ext_ctype;
pub mod ext_json;
pub mod ext_json_encoder;
pub mod ext_json_parser;
pub mod ext_json_scanner;
pub mod ext_pcre;
pub mod ext_reflection;
pub mod ext_standard_streamsfuncs;
pub mod zend_alloc_shim;
pub mod zend_alloc_shim_generated;
pub mod zend_exceptions;
pub mod zend_execute_API;
pub mod zend_float;
pub mod zend_gc;
pub mod harness;
// Round 501: lexbor encoding/url/unicode/punycode live in their own
// crates (generated data tables; see Cargo.toml). Nothing in Rust
// names them — the uri/dom modules call them through extern "C" —
// so re-export them here to keep their rlibs on the link line.
pub use php_c2rust_lexbor;
pub use php_c2rust_lexbor_encoding_multi;
pub use php_c2rust_lexbor_encoding_single;
pub use php_c2rust_lexbor_unicode;
pub use php_c2rust_uriparser;
// Round 502: lexbor html, same re-export link trick as round 501.
pub use php_c2rust_lexbor_html;
pub mod cli_server;
pub mod ps_title;
pub mod zend_object_handlers;
pub mod zend_objects;
pub mod zend_objects_API;
pub mod zend_operators;
pub mod zend_strtod;
pub mod zend_variables;
pub mod zend_hash;
pub mod zend_string;

/// Test-harness helper: start the real Zend memory manager once per process
/// and hold a process-wide lock for the duration of the calling test.
///
/// The translated code allocates through the MM, so tests must call this
/// before any allocation. It mirrors the C engine calling
/// `start_memory_manager()` during startup (Zend/zend_alloc.c). It also
/// runs `zend_interned_strings_init()` (Zend/zend_string.c), which builds
/// the interned `zend_empty_string`, the 256 one-char strings and the
/// known-strings table that `zend_long_to_str` / `zend_double_to_str` /
/// `zval_get_string_func` read — without it those return null pointers.
/// The lock is required because Rust runs a test binary's tests on
/// parallel threads while the NTS Zend MM is single-threaded global state:
/// without it, tests racing on the shared heap segfault (verified 2026-12-01).
/// Bind the returned guard (`let _mm = init_mm_for_tests();`) so it lives
/// until the end of the test.
pub fn init_mm_for_tests() -> std::sync::MutexGuard<'static, ()> {
    static MM_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let guard = MM_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    static ONCE: ::std::sync::Once = ::std::sync::Once::new();
    ONCE.call_once(|| unsafe {
        zend_alloc::start_memory_manager();
        zend_string::zend_interned_strings_init();
    });
    guard
}
pub mod ext_random_csprng;
pub mod ext_random_engine_mt19937;
pub mod ext_random_engine_pcgoneseq128xslrr64;
pub mod ext_random_engine_secure;
pub mod ext_random_engine_user;
pub mod ext_random_engine_xoshiro256starstar;
pub mod ext_random_gammasection;
pub mod ext_random_random;
pub mod ext_random_randomizer;
pub mod ext_random_zend_utils;
pub mod ext_spl_array;
pub mod ext_spl_directory;
pub mod ext_spl_dllist;
pub mod ext_spl_exceptions;
pub mod ext_spl_fixedarray;
pub mod ext_spl_functions;
pub mod ext_spl_heap;
pub mod ext_spl_iterators;
pub mod ext_spl_observer;
pub mod ext_spl_php_spl;
pub mod ext_standard_type;
pub mod ext_standard_crypt;
pub mod ext_standard_crypt_sha256;
pub mod ext_standard_crypt_sha512;
pub mod ext_standard_php_crypt_r;
pub mod ext_standard_crypt_blowfish;
pub mod ext_standard_crypt_freesec;
pub mod ext_hash_hash;
pub mod ext_hash_adler32;
pub mod ext_hash_crc32;
pub mod ext_hash_fnv;
pub mod ext_hash_gost;
pub mod ext_hash_haval;
pub mod ext_hash_joaat;
pub mod ext_hash_md;
pub mod ext_hash_murmur;
pub mod ext_hash_murmur_pmurhash;
pub mod ext_hash_murmur_pmurhash128;
pub mod ext_hash_ripemd;
pub mod ext_hash_sha;
pub mod ext_hash_sha3;
pub mod ext_hash_sha3_keccakhash;
pub mod ext_hash_sha3_keccakp1600_opt64;
pub mod ext_hash_sha3_keccaksponge;
pub mod ext_hash_sha_ni;
pub mod ext_hash_sha_sse2;
pub mod ext_hash_snefru;
pub mod ext_hash_tiger;
pub mod ext_hash_whirlpool;
pub mod ext_hash_xxhash;
pub mod ext_opcache_zend_accelerator_api;
pub mod ext_opcache_zend_accelerator_debug;
pub mod ext_opcache_zend_accelerator_hash;
pub mod ext_opcache_shared_alloc_shm;
pub mod ext_opcache_shared_alloc_posix;
pub mod ext_opcache_shared_alloc_mmap;
pub mod ext_opcache_zend_accelerator_blacklist;
pub mod ext_opcache_zend_accelerator_util_funcs;
pub mod ext_opcache_zend_persist_calc;
pub mod ext_opcache_zend_shared_alloc;
pub mod ext_opcache_zend_accelerator_module;
pub mod ext_opcache_zend_persist;
pub mod ext_opcache_zend_file_cache;
pub mod ext_opcache_zend_accelerator;
