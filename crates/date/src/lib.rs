//! ext/date + timelib modules, split out of the main crate in
//! round 518 (547k lines, mostly generated timezone tables):
//! the main crate's rustc exceeded the 6 GiB build cell once
//! ext/intl stage 1 landed, even with intl in its own crate.
//! Same split pattern as the lexbor/intl crates; symbols
//! resolve through extern "C".

pub mod ext_date;
pub mod ext_date_lib_astro;
pub mod ext_date_lib_dow;
pub mod ext_date_lib_interval;
pub mod ext_date_lib_parse_date_core;
pub mod ext_date_lib_parse_date_scan_a;
pub mod ext_date_lib_parse_date_scan_b;
pub mod ext_date_lib_parse_iso_intervals;
pub mod ext_date_lib_parse_posix;
pub mod ext_date_lib_parse_tz;
pub mod ext_date_lib_timelib;
pub mod ext_date_lib_tm2unixtime;
pub mod ext_date_lib_unixtime2tm;
pub mod date_core;
