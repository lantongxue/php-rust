//! PHP ext/opcache (23 translated TUs), split out of the main
//! crate into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer incl.
//! the JIT IR translation and still contain translated unsafe
//! FFI code, quarantined to this crate; native dependency:
//! none (libc only). JIT coupling assessed round 12: internal
//! `crate::ext_opcache_*` references stay valid in-crate,
//! `crate::zend_alloc::` resolves to the extern shim in
//! zend_alloc.rs, `crate::zend_API::VaListImpl` to the local
//! valist copy. The main crate re-exports the modules so
//! existing paths keep working and main-line merges stay
//! small.

pub mod opcache_core;
pub mod valist;
pub mod zend_alloc;
pub mod zend_API {
    pub use crate::valist::VaListImpl;
}

pub mod ext_opcache_jit_ir;
pub mod ext_opcache_jit_ir_cfg;
pub mod ext_opcache_jit_ir_check;
pub mod ext_opcache_jit_ir_dump;
pub mod ext_opcache_jit_ir_gcm;
pub mod ext_opcache_jit_ir_patch;
pub mod ext_opcache_jit_ir_sccp;
pub mod ext_opcache_jit_ir_ra;
pub mod ext_opcache_jit_ir_dasm;
pub mod ext_opcache_jit_ir_emit;
pub mod ext_opcache_jit_ir_gdb;
pub mod ext_opcache_jit_zend_jit_ir;
pub mod ext_opcache_jit_zend_jit_vm_helpers;
pub mod ext_opcache_jit_zend_jit_helpers;
pub mod ext_opcache_jit_ir_perf;
pub mod ext_opcache_jit_ir_save;
pub mod ext_opcache_jit_ir_strtab;
pub mod ext_opcache_shared_alloc_mmap;
pub mod ext_opcache_shared_alloc_posix;
pub mod ext_opcache_shared_alloc_shm;
pub mod ext_opcache_zend_accelerator;
pub mod ext_opcache_zend_accelerator_api;
pub mod ext_opcache_zend_accelerator_blacklist;
pub mod ext_opcache_zend_accelerator_debug;
pub mod ext_opcache_zend_accelerator_hash;
pub mod ext_opcache_zend_accelerator_module;
pub mod ext_opcache_zend_accelerator_util_funcs;
pub mod ext_opcache_zend_file_cache;
pub mod ext_opcache_zend_persist;
pub mod ext_opcache_zend_persist_calc;
pub mod ext_opcache_zend_shared_alloc;
