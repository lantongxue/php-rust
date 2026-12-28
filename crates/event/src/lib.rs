//! PECL event 4.0.2 translation: all 16 TUs (11,529 C lines
//! incl. headers) c2rust-translated against php 8.5 headers +
//! libevent 2.1.12 headers with the config.m4 default config
//! (extra/openssl/sockets on, pthreads/debug/custom namespace
//! off). Round 617 chunk 1: src/fe, src/pe, src/util,
//! classes/event_config, classes/event_util (1,044 C lines).
//! Round 618 chunk 2: php_event.c + remaining 10 classes TUs
//! (8,036 C lines); module registered in src/harness.rs after
//! xdebug. Own crate at opt-level 0 like crates/xdebug.
#![allow(dead_code, non_camel_case_types, non_snake_case,
        non_upper_case_globals, unused_assignments, unused_mut,
        unused_imports, unused_variables, clippy::all)]
pub mod event_core;
pub mod ext_event_src_fe;
pub mod ext_event_src_pe;
pub mod ext_event_src_util;
pub mod ext_event_classes_event_config;
pub mod ext_event_classes_event_util;
pub mod ext_event_php_event;
pub mod ext_event_classes_base;
pub mod ext_event_classes_event;
pub mod ext_event_classes_buffer;
pub mod ext_event_classes_dns;
pub mod ext_event_classes_listener;
pub mod ext_event_classes_ssl_context;
pub mod ext_event_classes_http;
pub mod ext_event_classes_buffer_event;
pub mod ext_event_classes_http_request;
pub mod ext_event_classes_http_connection;
