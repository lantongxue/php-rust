//! Round 551: sapi/fpm translated mechanically with c2rust
//! from the 29 upstream C TUs (24 in fpm/ including
//! fpm_trace.c + fpm_trace_ptrace.c, 5 in fpm/events/;
//! fpm_systemd.c is not built, the oracle has no
//! --with-fpm-systemd, see NOTES.md), built as an rlib linked
//! into the php-fpm bin target (src/bin/php-fpm.rs) exactly
//! like the C build links the SAPI against libphp. The TUs
//! talk to each other and to the engine through extern "C"
//! declarations resolved by the linker, as in the C build.
//! main/fastcgi.c (PHP_FASTCGI_OBJS, shared with php-cgi in
//! the C build) is translated in the main crate as
//! src/main_fastcgi.rs.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, dead_code, unused_mut, unused_variables, unused_assignments, improper_ctypes)]

pub mod valist;
pub mod fpm_core;
pub mod fpm;
pub mod fpm_children;
pub mod fpm_cleanup;
pub mod fpm_clock;
pub mod fpm_conf;
pub mod fpm_env;
pub mod fpm_events;
pub mod fpm_log;
pub mod fpm_main;
pub mod fpm_php;
pub mod fpm_php_trace;
pub mod fpm_process_ctl;
pub mod fpm_request;
pub mod fpm_shm;
pub mod fpm_scoreboard;
pub mod fpm_signals;
pub mod fpm_sockets;
pub mod fpm_status;
pub mod fpm_stdio;
pub mod fpm_trace;
pub mod fpm_trace_ptrace;
pub mod fpm_unix;
pub mod fpm_worker_pool;
pub mod zlog;
pub mod events_select;
pub mod events_poll;
pub mod events_epoll;
pub mod events_kqueue;
pub mod events_port;
