//! Zend allocator entry points used by the JIT IR layer
//! (ir_mem_* under IR_PHP). Declared as extern "C" here so
//! ext_opcache_jit_ir{,_strtab} keep their
//! `crate::zend_alloc::` paths after the move out of the main
//! crate (pure-Rust line round 12); the symbols are defined by
//! the main crate's zend_alloc translation and resolve at link
//! time, same pattern as crates/apcu.

use ::core::ffi::c_void;
use libc::size_t;

extern "C" {
    pub fn _emalloc(size: size_t) -> *mut c_void;
    pub fn _ecalloc(nmemb: size_t, size: size_t) -> *mut c_void;
    pub fn _erealloc(ptr: *mut c_void, size: size_t) -> *mut c_void;
    pub fn _efree(ptr: *mut c_void);
}
