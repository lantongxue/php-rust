//! PHP ext/bcmath (24 translated TUs), split out of
//! `crates/ext` into its own crate on the pure-Rust line (one
//! extension per crate, mainstream Rust workspace layout).
//!
//! The modules here are the Zend-facing adapter layer and still
//! contain translated unsafe FFI code, quarantined to this
//! crate; native dependency: none (in-tree libbcmath translation). `crates/ext` re-exports the
//! modules so existing paths keep working and main-line merges
//! stay small.

pub mod bcmath_core;
pub mod ext_bcmath_bcmath;
pub mod ext_bcmath_libbcmath_src_add;
pub mod ext_bcmath_libbcmath_src_compare;
pub mod ext_bcmath_libbcmath_src_convert;
pub mod ext_bcmath_libbcmath_src_div;
pub mod ext_bcmath_libbcmath_src_divmod;
pub mod ext_bcmath_libbcmath_src_doaddsub;
pub mod ext_bcmath_libbcmath_src_floor_or_ceil;
pub mod ext_bcmath_libbcmath_src_init;
pub mod ext_bcmath_libbcmath_src_int2num;
pub mod ext_bcmath_libbcmath_src_long2num;
pub mod ext_bcmath_libbcmath_src_nearzero;
pub mod ext_bcmath_libbcmath_src_neg;
pub mod ext_bcmath_libbcmath_src_num2long;
pub mod ext_bcmath_libbcmath_src_num2str;
pub mod ext_bcmath_libbcmath_src_raise;
pub mod ext_bcmath_libbcmath_src_raisemod;
pub mod ext_bcmath_libbcmath_src_recmul;
pub mod ext_bcmath_libbcmath_src_rmzero;
pub mod ext_bcmath_libbcmath_src_round;
pub mod ext_bcmath_libbcmath_src_sqrt;
pub mod ext_bcmath_libbcmath_src_str2num;
pub mod ext_bcmath_libbcmath_src_sub;
pub mod ext_bcmath_libbcmath_src_zero;
