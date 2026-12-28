//! PHP ext/openssl (6 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: libssl/libcrypto (OpenSSL). `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod openssl_core;
pub mod ext_openssl_openssl;
pub mod ext_openssl_openssl_backend_common;
pub mod ext_openssl_openssl_backend_v1;
pub mod ext_openssl_openssl_backend_v3;
pub mod ext_openssl_openssl_pwhash;
pub mod ext_openssl_xp_ssl;
