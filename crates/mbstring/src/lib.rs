//! PHP ext/mbstring (40 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: oniguruma (mbregex) and libmbfl. `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod ext_mbstring_libmbfl_filters_html_entities;
pub mod ext_mbstring_libmbfl_filters_mbfilter_7bit;
pub mod ext_mbstring_libmbfl_filters_mbfilter_base64;
pub mod ext_mbstring_libmbfl_filters_mbfilter_cjk;
pub mod ext_mbstring_libmbfl_filters_mbfilter_htmlent;
pub mod ext_mbstring_libmbfl_filters_mbfilter_qprint;
pub mod ext_mbstring_libmbfl_filters_mbfilter_singlebyte;
pub mod ext_mbstring_libmbfl_filters_mbfilter_ucs2;
pub mod ext_mbstring_libmbfl_filters_mbfilter_ucs4;
pub mod ext_mbstring_libmbfl_filters_mbfilter_utf16;
pub mod ext_mbstring_libmbfl_filters_mbfilter_utf32;
pub mod ext_mbstring_libmbfl_filters_mbfilter_utf7;
pub mod ext_mbstring_libmbfl_filters_mbfilter_utf7imap;
pub mod ext_mbstring_libmbfl_filters_mbfilter_utf8;
pub mod ext_mbstring_libmbfl_filters_mbfilter_uuencode;
pub mod ext_mbstring_libmbfl_mbfl_mbfilter;
pub mod ext_mbstring_libmbfl_mbfl_mbfilter_8bit;
pub mod ext_mbstring_libmbfl_mbfl_mbfilter_pass;
pub mod ext_mbstring_libmbfl_mbfl_mbfilter_wchar;
pub mod ext_mbstring_libmbfl_mbfl_mbfl_convert;
pub mod ext_mbstring_libmbfl_mbfl_mbfl_encoding;
pub mod ext_mbstring_libmbfl_mbfl_mbfl_filter_output;
pub mod ext_mbstring_libmbfl_mbfl_mbfl_language;
pub mod ext_mbstring_libmbfl_mbfl_mbfl_memory_device;
pub mod ext_mbstring_libmbfl_mbfl_mbfl_string;
pub mod ext_mbstring_libmbfl_nls_nls_de;
pub mod ext_mbstring_libmbfl_nls_nls_en;
pub mod ext_mbstring_libmbfl_nls_nls_hy;
pub mod ext_mbstring_libmbfl_nls_nls_ja;
pub mod ext_mbstring_libmbfl_nls_nls_kr;
pub mod ext_mbstring_libmbfl_nls_nls_neutral;
pub mod ext_mbstring_libmbfl_nls_nls_ru;
pub mod ext_mbstring_libmbfl_nls_nls_tr;
pub mod ext_mbstring_libmbfl_nls_nls_ua;
pub mod ext_mbstring_libmbfl_nls_nls_uni;
pub mod ext_mbstring_libmbfl_nls_nls_zh;
pub mod ext_mbstring_mb_gpc;
pub mod ext_mbstring_mbstring;
pub mod ext_mbstring_php_mbregex;
pub mod ext_mbstring_php_unicode;
pub mod mbstring_core;
