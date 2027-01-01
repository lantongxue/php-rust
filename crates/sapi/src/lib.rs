//! SAPI/harness modules extracted from the root crate (pure-Rust line
//! round 175): harness/cgi/cli_server/alloc_shim sit above every
//! extension crate, so they form their own crate instead of joining
//! zend-core (which extensions depend on). FFI quarantine crate.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, dead_code, clippy::all)]

pub use php_zend_type_core as zend_type_core;
pub use php_c2rust_ctype::{ext_ctype};
pub use php_c2rust_hash::{ext_hash_hash};
pub use php_c2rust_json::{ext_json};
pub use php_c2rust_main::{main_content_types, main_fastcgi, main_fopen_wrappers, main_main, main_output, main_php_ini, main_printf, main_rfc1867, main_sapi, main_spprintf, main_streams, main_streams_glob_wrapper, main_streams_memory, main_streams_plain_wrapper, main_streams_userspace, main_ticks, main_variables};
pub use php_c2rust_opcache::{ext_opcache_jit_zend_jit_ir, ext_opcache_shared_alloc_mmap, ext_opcache_zend_accelerator, ext_opcache_zend_accelerator_module, ext_opcache_zend_persist};
pub use php_c2rust_pcre::{ext_pcre};
pub use php_c2rust_random::{ext_random_random};
pub use php_c2rust_reflection::{ext_reflection};
pub use php_c2rust_spl::{ext_spl_array, ext_spl_directory, ext_spl_dllist, ext_spl_exceptions, ext_spl_fixedarray, ext_spl_heap, ext_spl_iterators, ext_spl_observer, ext_spl_php_spl};
pub use php_c2rust_standard::{ext_standard_basic_functions, ext_standard_head, ext_standard_string};
pub use php_c2rust_uri::{ext_uri_php_uri, ext_uri_uri_parser_whatwg};
pub use php_zend_core::{ps_title, sccp, zend, zend_API, zend_alloc, zend_attributes, zend_builtin_functions, zend_call_stack, zend_closures, zend_compile, zend_constants, zend_default_classes, zend_enum, zend_exceptions, zend_execute, zend_execute_API, zend_extensions, zend_fibers, zend_gc, zend_generators, zend_hash, zend_ini, zend_interfaces, zend_iterators, zend_language_scanner, zend_lazy_objects, zend_list, zend_llist, zend_objects_API, zend_observer, zend_opcode, zend_operators, zend_optimizer, zend_signal, zend_stack, zend_stream, zend_string, zend_system_id, zend_variables, zend_weakrefs};
pub mod harness;
pub mod internal_extensions;
pub mod cgi;
pub mod cli_server;
pub mod zend_alloc_shim;
pub mod zend_alloc_shim_generated;

/// Test-harness helper: start the real Zend memory manager once per process
/// and hold a process-wide lock for the duration of the calling test.
///
/// The translated code allocates through the MM, so tests must call this
/// before any allocation. It mirrors the C engine calling
/// `start_memory_manager()` during startup (Zend/zend_alloc.c). It also
/// runs `zend_interned_strings_init()` (Zend/zend_string.c), which builds
/// the interned `zend_empty_string.get()`, the 256 one-char strings and the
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
