//! Extern declarations for the #[no_mangle] sapi_globals /
//! sapi_module statics defined by the main crate's generated
//! shim, so main_sapi keeps its
//! `crate::zend_alloc_shim_generated::` path after the move
//! out of the main crate (pure-Rust line round 12).

use php_c2rust_opcache::ext_opcache_zend_accelerator::{
    sapi_globals_struct, sapi_module_struct,
};

extern "C" {
    pub static mut sapi_globals: sapi_globals_struct;
    pub static mut sapi_module: sapi_module_struct;
}
