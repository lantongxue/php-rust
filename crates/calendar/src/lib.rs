//! PHP ext/calendar (7 translated TUs), split out of `crates/ext`
//! into its own crate on the pure-Rust line (one extension per
//! crate, mainstream Rust workspace layout).
//!
//! The date arithmetic itself lives in the
//! `#![forbid(unsafe_code)]` `php-calendar-algorithms` crate; the
//! modules here are the Zend-facing adapter layer (module entry,
//! function table, zval conversion) and still contain translated
//! unsafe FFI code, quarantined to this crate. `crates/ext`
//! re-exports these modules so existing paths
//! (`php_c2rust_ext::ext_calendar_*`) keep working and main-line
//! merges stay small.

pub mod calendar_core;
pub mod ext_calendar_calendar;
pub mod ext_calendar_cal_unix;
pub mod ext_calendar_dow;
pub mod ext_calendar_easter;
pub mod ext_calendar_french;
pub mod ext_calendar_gregor;
pub mod ext_calendar_jewish;
