//! Round-617 PECL event 4.0.2 translation chunk 1: src/fe.c,
//! src/pe.c, src/util.c, classes/event_config.c,
//! classes/event_util.c (1,044 C lines), c2rust-translated against
//! php 8.5 headers + libevent 2.1.12 headers with the config.m4
//! default config (extra/openssl/sockets on, pthreads/debug/custom
//! namespace off). Own crate at opt-level 0 like crates/xdebug.
//! Not yet wired into the workspace or registered as a module;
//! deferred.rs holds loud-abort stubs for symbols defined in the
//! not-yet-translated TUs. See tmp/r617-event/notes.md.
#![allow(dead_code, non_camel_case_types, non_snake_case,
        non_upper_case_globals, unused_assignments, unused_mut,
        unused_imports, unused_variables, clippy::all)]
pub mod deferred;
pub mod ext_event_src_fe;
pub mod ext_event_src_pe;
pub mod ext_event_src_util;
pub mod ext_event_classes_event_config;
pub mod ext_event_classes_event_util;
