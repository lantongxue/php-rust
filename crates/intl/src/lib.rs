//! Round-518 ext/intl modules of the php-c2rust translation.
//!
//! Stages 1-5: core C TUs c2rust-translated (php_intl,
//! intl_convert, intl_error, common/common_error); C++ parts
//! hand-translated (intl_convertcpp, common/common_enum
//! constants, collator symbols, normalizer class + normalize),
//! binding ICU 74 via its C API. Absent classes/functions are
//! listed in NOTES R522, not stubbed.
//!
//! Own crate (like the lexbor splits): adding these modules to
//! crates/ext pushed the main crate's rustc past the 6 GiB
//! build cell (measured OOM, RSS 5.2 GiB); intl will also grow
//! by ~20k upstream lines in later stages.

pub mod ext_intl_php_intl;
pub mod ext_intl_intl_convert;
pub mod ext_intl_intl_convertcpp;
pub mod ext_intl_intl_error;
pub mod ext_intl_common_common_error;
pub mod ext_intl_common_common_enum;
pub mod ext_intl_collator_collator_class;
pub mod ext_intl_normalizer_normalizer_class;
pub mod ext_intl_normalizer_normalizer_normalize;
pub mod ext_intl_stage2_common;
pub mod ext_intl_stage2_arginfo;
pub mod ext_intl_grapheme_grapheme_util;
pub mod ext_intl_grapheme_grapheme_string;
pub mod ext_intl_idn_idn;
pub mod ext_intl_locale_locale_methods;
pub mod ext_intl_locale_locale_class;
pub mod ext_intl_stage3_common;
pub mod ext_intl_transliterator;
pub mod ext_intl_collator_methods;
pub mod ext_intl_stage4_common;
pub mod ext_intl_numberformatter;
pub mod ext_intl_listformatter;
pub mod ext_intl_messageformatter;
pub mod ext_intl_stage5_common;
pub mod ext_intl_stage5_arginfo;
pub mod ext_intl_stage5_calendar;
pub mod ext_intl_stage5_dateformatter;
pub mod ext_intl_stage5_handlers;
