//! Re-export of the shared forbid php-zend-type-core crate
//! (pure-Rust line round 26); kernels live there so extension
//! crates can wire their static-inline copies too.
pub use php_zend_type_core::{
    identical_decision, is_true_value, legacy_type_known_id, type_name_by_const,
    IdenticalDecision, IsTrueDecision, IsTrueInput,
};
