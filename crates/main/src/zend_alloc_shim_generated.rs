//! Extern declarations for the #[no_mangle] sapi_globals.get() /
//! sapi_module.get() statics defined by the main crate's generated
//! shim, so main_sapi keeps its
//! `crate::zend_alloc_shim_generated::` path after the move
//! out of the main crate (pure-Rust line round 12).

pub use php_zend_core::sapi_globals::sapi_globals;
pub use php_zend_core::sapi_globals::sapi_module;
use php_c2rust_opcache::ext_opcache_zend_accelerator::{
    sapi_globals_struct, sapi_module_struct,
};

unsafe extern "C" {
}
