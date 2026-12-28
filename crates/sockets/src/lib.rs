//! PHP ext/sockets (5 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: libc socket syscalls. `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod sockets_core;
pub mod ext_sockets_conversions;
pub mod ext_sockets_multicast;
pub mod ext_sockets_sendrecvmsg;
pub mod ext_sockets_sockaddr_conv;
pub mod ext_sockets_sockets;
