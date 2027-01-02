//! Zend allocator entry points used by the JIT IR layer
//! (ir_mem_* under IR_PHP). Declared as extern "C" here so
//! ext_opcache_jit_ir{,_strtab} keep their
//! `crate::zend_alloc::` paths after the move out of the main
//! crate (pure-Rust line round 12); the symbols are defined by
//! the main crate's zend_alloc translation and resolve at link
//! time, same pattern as crates/apcu.

pub(crate) use php_zend_core::zend_alloc::_ecalloc;
pub(crate) use php_zend_core::zend_alloc::_efree;
pub(crate) use php_zend_core::zend_alloc::_emalloc;
pub(crate) use php_zend_core::zend_alloc::_erealloc;
pub(crate) use ::core::ffi::c_void;
pub(crate) use libc::size_t;

unsafe extern "C" {




}
