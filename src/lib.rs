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

pub use php_zend_core::zend; // pure-Rust line round 174: crates/zend-core
pub use php_zend_core::zend_API; // pure-Rust line round 174: crates/zend-core
pub use php_zend_core::zend_ast; // pure-Rust line round 174: crates/zend-core
pub use php_zend_core::zend_alloc; // pure-Rust line round 172: crates/zend-core
pub use php_zend_core::zend_compile; // pure-Rust line round 174: crates/zend-core
pub use php_zend_core::zend_execute; // pure-Rust line round 174: crates/zend-core
pub use php_zend_core::zend_language_parser; // pure-Rust line round 174: crates/zend-core
pub use php_zend_core::zend_language_scanner; // pure-Rust line round 174: crates/zend-core
pub use php_zend_core::zend_ini_parser; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::zend_ini_scanner; // pure-Rust line round 170: crates/zend-core
pub use php_zend_core::zend_list; // pure-Rust line round 171: crates/zend-core
pub use php_zend_core::zend_stream; // pure-Rust line round 171: crates/zend-core
pub use php_zend_core::zend_stack; // pure-Rust line round 169: crates/zend-core
pub use php_zend_core::zend_ptr_stack; // pure-Rust line round 169: crates/zend-core
pub use php_zend_core::zend_llist; // pure-Rust line round 169: crates/zend-core
pub use php_zend_core::zend_lazy_objects; // pure-Rust line round 172: crates/zend-core
pub use php_zend_core::zend_fibers; // pure-Rust line round 171: crates/zend-core
pub use php_zend_core::zend_weakrefs; // pure-Rust line round 172: crates/zend-core
pub use php_zend_core::zend_constants; // pure-Rust line round 172: crates/zend-core
pub use php_zend_core::zend_attributes; // pure-Rust line round 172: crates/zend-core
pub use php_zend_core::zend_opcode; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::zend_observer; // pure-Rust line round 169: crates/zend-core
pub use php_zend_core::zend_interfaces; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::zend_inheritance; // pure-Rust line round 174: crates/zend-core
pub use php_zend_core::zend_extensions; // pure-Rust line round 169: crates/zend-core
pub use php_zend_core::zend_builtin_functions; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::zend_closures; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::zend_cpuinfo; // pure-Rust line round 169: crates/zend-core
pub use php_zend_core::zend_default_classes; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::zend_enum; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::zend_gdb; // pure-Rust line round 169: crates/zend-core
pub use php_zend_core::zend_generators; // pure-Rust line round 170: crates/zend-core
pub use php_zend_core::zend_hrtime; // pure-Rust line round 172: crates/zend-core
pub use php_zend_core::zend_ini; // pure-Rust line round 172: crates/zend-core
pub use php_zend_core::zend_iterators; // pure-Rust line round 171: crates/zend-core
pub use php_zend_core::zend_virtual_cwd; // pure-Rust line round 170: crates/zend-core
pub use php_zend_core::zend_property_hooks; // pure-Rust line round 172: crates/zend-core
pub use php_zend_core::zend_vm_opcodes; // pure-Rust line round 169: crates/zend-core
pub use php_c2rust_standard::ext_standard_basic_functions; // pure-Rust line: crates/standard
pub use php_zend_core::zend_sort; // pure-Rust line round 169: crates/zend-core
pub use php_zend_core::zend_sort_core; // pure-Rust line round 169: crates/zend-core
pub use php_zend_core::zend_hash_core; // pure-Rust line round 171: crates/zend-core
pub use php_zend_core::zend_smart_str_core; // pure-Rust line round 171: crates/zend-core
pub use php_zend_core::zend_ini_quantity_core; // pure-Rust line round 171: crates/zend-core
pub use php_zend_core::zend_binary_strcmp_core; // pure-Rust line round 171: crates/zend-core
pub use php_zend_core::zend_numeric_string_core; // pure-Rust line round 171: crates/zend-core
pub use php_zend_core::zend_memnstr_core; // pure-Rust line round 171: crates/zend-core
pub use php_zend_core::zend_case_core; // pure-Rust line round 171: crates/zend-core
pub use php_zend_core::zend_arith_core; // pure-Rust line round 171: crates/zend-core
pub mod zend_type_core;
pub use php_zend_core::zend_print_core; // pure-Rust line round 171: crates/zend-core
pub use php_zend_core::zend_call_stack; // pure-Rust line round 169: crates/zend-core
pub use php_zend_core::zend_smart_str; // pure-Rust line round 171: crates/zend-core
pub use php_zend_core::zend_multibyte; // pure-Rust line round 169: crates/zend-core
pub use php_zend_core::zend_highlight_core; // pure-Rust line round 171: crates/zend-core
pub use php_zend_core::zend_highlight; // pure-Rust line round 171: crates/zend-core
pub use php_zend_core::zend_signal; // pure-Rust line round 170: crates/zend-core
pub use php_c2rust_standard::ext_standard_string; // pure-Rust line: crates/standard
pub use php_c2rust_main::main_streams; // pure-Rust line: crates/main
pub use php_c2rust_main::main_streams_plain_wrapper; // pure-Rust line: crates/main
pub use php_c2rust_main::main_fopen_wrappers; // pure-Rust line: crates/main
pub use php_c2rust_main::main_streams_transports; // pure-Rust line: crates/main
pub use php_c2rust_main::main_streams_filter; // pure-Rust line: crates/main
pub use php_c2rust_main::main_streams_cast; // pure-Rust line: crates/main
pub use php_c2rust_main::main_streams_glob_wrapper; // pure-Rust line: crates/main
pub use php_c2rust_main::main_streams_mmap; // pure-Rust line: crates/main
pub use php_c2rust_main::main_snprintf; // pure-Rust line: crates/main
pub use php_c2rust_main::main_safe_bcmp; // pure-Rust line: crates/main
pub use php_c2rust_main::main_spprintf; // pure-Rust line: crates/main
pub use php_c2rust_main::main_printf; // pure-Rust line: crates/main
pub use php_c2rust_main::main_php_glob; // pure-Rust line: crates/main
pub use php_c2rust_main::main_content_types; // pure-Rust line: crates/main
pub use php_c2rust_main::main_fastcgi; // pure-Rust line: crates/main
pub use php_c2rust_main::main_main; // pure-Rust line: crates/main
pub use php_c2rust_main::main_php_ini; // pure-Rust line: crates/main
pub use php_c2rust_main::main_ticks; // pure-Rust line: crates/main
pub use php_c2rust_main::main_streams_userspace; // pure-Rust line: crates/main
pub use php_c2rust_main::main_output; // pure-Rust line: crates/main
pub use php_zend_core::zend_optimizer; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::nop_removal; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::zend_call_graph; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::zend_dfg; // pure-Rust line round 172: crates/zend-core
pub use php_zend_core::pass1; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::optimize_func_calls; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::escape_analysis; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::compact_vars; // pure-Rust line round 172: crates/zend-core
pub use php_zend_core::optimize_temp_vars_5; // pure-Rust line round 172: crates/zend-core
pub use php_zend_core::pass3; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::zend_func_info; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::scdf; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::dce; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::compact_literals; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::zend_cfg; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::zend_dump; // pure-Rust line round 170: crates/zend-core
pub use php_zend_core::dfa_pass; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::zend_ssa; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::block_pass; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::sccp; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::zend_inference; // pure-Rust line round 173: crates/zend-core
pub use php_c2rust_main::main_streams_memory; // pure-Rust line: crates/main
pub use php_c2rust_main::main_streams_xp_socket; // pure-Rust line: crates/main
pub use php_c2rust_main::main_network; // pure-Rust line: crates/main
pub use php_c2rust_standard::ext_standard_info; // pure-Rust line: crates/standard
pub use php_c2rust_main::main_open_temporary_file; // pure-Rust line: crates/main
pub use php_c2rust_main::main_variables; // pure-Rust line: crates/main
pub use php_c2rust_main::main_rfc1867; // pure-Rust line: crates/main
pub use php_c2rust_main::main_php_syslog; // pure-Rust line: crates/main
pub use php_c2rust_main::main_getopt; // pure-Rust line: crates/main
pub use php_c2rust_main::main_sapi; // pure-Rust line: crates/main
pub use php_c2rust_standard::ext_standard_head; // pure-Rust line: crates/standard
pub use php_zend_core::zend_system_id; // pure-Rust line round 174: crates/zend-core
pub use php_c2rust_uri::ext_uri_php_uri; // pure-Rust line: crates/uri
pub use php_c2rust_uri::ext_uri_php_uri_common; // pure-Rust line: crates/uri
pub use php_c2rust_uri::ext_uri_uri_parser_php_parse_url; // pure-Rust line: crates/uri
pub use php_c2rust_uri::ext_uri_uri_parser_rfc3986; // pure-Rust line: crates/uri
pub use php_c2rust_uri::ext_uri_uri_parser_whatwg; // pure-Rust line: crates/uri
pub use php_c2rust_ctype::ext_ctype; // pure-Rust line: crates/ctype
pub use php_c2rust_json::ext_json; // pure-Rust line: crates/json
pub use php_c2rust_json::ext_json_encoder; // pure-Rust line: crates/json
pub use php_c2rust_json::ext_json_parser; // pure-Rust line: crates/json
pub use php_c2rust_json::ext_json_scanner; // pure-Rust line: crates/json
pub use php_c2rust_pcre::ext_pcre; // pure-Rust line: crates/pcre
pub use php_c2rust_reflection::ext_reflection; // pure-Rust line: crates/reflection
pub mod zend_alloc_shim;
pub mod zend_alloc_shim_generated;
pub use php_zend_core::zend_exceptions; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::zend_execute_API; // pure-Rust line round 174: crates/zend-core
pub use php_zend_core::zend_float; // pure-Rust line round 170: crates/zend-core
pub use php_zend_core::zend_gc; // pure-Rust line round 172: crates/zend-core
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
pub use php_c2rust_xdebug;
pub use php_c2rust_event;
pub use php_c2rust_igbinary;
pub use php_c2rust_msgpack;
pub mod cli_server;
pub mod cgi;
pub use php_zend_core::ps_title; // pure-Rust line round 169: crates/zend-core
pub use php_zend_core::zend_object_handlers; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::zend_objects; // pure-Rust line round 172: crates/zend-core
pub use php_zend_core::zend_objects_API; // pure-Rust line round 172: crates/zend-core
pub use php_zend_core::zend_operators; // pure-Rust line round 173: crates/zend-core
pub use php_zend_core::zend_strtod; // pure-Rust line round 170: crates/zend-core
pub use php_zend_core::zend_variables; // pure-Rust line round 172: crates/zend-core
pub use php_zend_core::zend_hash; // pure-Rust line round 172: crates/zend-core
pub use php_zend_core::zend_string; // pure-Rust line round 171: crates/zend-core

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
pub use php_c2rust_random::ext_random_csprng; // pure-Rust line: crates/random
pub use php_c2rust_random::ext_random_engine_mt19937; // pure-Rust line: crates/random
pub use php_c2rust_random::ext_random_engine_pcgoneseq128xslrr64; // pure-Rust line: crates/random
pub use php_c2rust_random::ext_random_engine_secure; // pure-Rust line: crates/random
pub use php_c2rust_random::ext_random_engine_user; // pure-Rust line: crates/random
pub use php_c2rust_random::ext_random_engine_xoshiro256starstar; // pure-Rust line: crates/random
pub use php_c2rust_random::ext_random_gammasection; // pure-Rust line: crates/random
pub use php_c2rust_random::ext_random_random; // pure-Rust line: crates/random
pub use php_c2rust_random::ext_random_randomizer; // pure-Rust line: crates/random
pub use php_c2rust_random::ext_random_zend_utils; // pure-Rust line: crates/random
pub use php_c2rust_spl::ext_spl_array; // pure-Rust line: crates/spl
pub use php_c2rust_spl::ext_spl_directory; // pure-Rust line: crates/spl
pub use php_c2rust_spl::ext_spl_dllist; // pure-Rust line: crates/spl
pub use php_c2rust_spl::ext_spl_exceptions; // pure-Rust line: crates/spl
pub use php_c2rust_spl::ext_spl_fixedarray; // pure-Rust line: crates/spl
pub use php_c2rust_spl::ext_spl_functions; // pure-Rust line: crates/spl
pub use php_c2rust_spl::ext_spl_heap; // pure-Rust line: crates/spl
pub use php_c2rust_spl::ext_spl_iterators; // pure-Rust line: crates/spl
pub use php_c2rust_spl::ext_spl_observer; // pure-Rust line: crates/spl
pub use php_c2rust_spl::ext_spl_php_spl; // pure-Rust line: crates/spl
pub use php_c2rust_hash::ext_hash_hash; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_adler32; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_crc32; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_fnv; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_gost; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_haval; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_joaat; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_md; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_murmur; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_murmur_pmurhash128; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_ripemd; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_sha; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_sha3; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_sha3_keccakhash; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_sha3_keccakp1600_opt64; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_sha3_keccaksponge; // pure-Rust line: crates/hash
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub use php_c2rust_hash::ext_hash_sha_ni; // pure-Rust line: crates/hash
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub use php_c2rust_hash::ext_hash_sha_sse2; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_snefru; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_tiger; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_whirlpool; // pure-Rust line: crates/hash
pub use php_c2rust_hash::ext_hash_xxhash; // pure-Rust line: crates/hash
pub use php_c2rust_opcache::ext_opcache_zend_accelerator_api; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_zend_accelerator_debug; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_zend_accelerator_hash; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_shared_alloc_shm; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_shared_alloc_posix; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_shared_alloc_mmap; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_zend_accelerator_blacklist; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_zend_accelerator_util_funcs; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_zend_persist_calc; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_zend_shared_alloc; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_zend_accelerator_module; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_zend_persist; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_zend_file_cache; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_zend_accelerator; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_jit_ir_strtab; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_jit_ir; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_jit_ir_patch; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_jit_ir_perf; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_jit_ir_save; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_jit_ir_check; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_jit_ir_cfg; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_jit_ir_dump; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_jit_ir_gcm; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_jit_ir_sccp; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_jit_ir_ra; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_jit_ir_dasm; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_jit_ir_emit; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_jit_ir_gdb; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_jit_zend_jit_ir; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_jit_zend_jit_vm_helpers; // pure-Rust line: crates/opcache
pub use php_c2rust_opcache::ext_opcache_jit_zend_jit_helpers; // pure-Rust line: crates/opcache
