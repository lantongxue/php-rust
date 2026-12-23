//! Re-export of the shared forbid php-zend-type-core crate
//! (pure-Rust line round 26); kernels live there so extension
//! crates can wire their static-inline copies too.
pub use php_zend_type_core::{instanceof_mode, interface_scan_contains, parent_walk_step, InstanceofMode, ParentWalkStep, string_compare_decision, StringCompareDecision, compare_objects_decision, compare_symbol_tables_equal, CompareObjectsDecision, add_array_decision, scalar_to_array_nan_warning, AddArrayDecision, get_string_decision, get_string_array_is_null, get_string_object_is_null, GetStringDecision, object_do_operation_applies, binop_do_operation_decision, BinopDoOperation, bitwise_both_long, is_reference_type, long_operand_decision, LongOperandDecision, try_get_long_decision, try_get_long_trailing_copy, TryGetLongDecision, get_long_decision, get_double_decision, get_long_string_decision, get_number_cast_usable, GetNumberDecision, GetLongStringDecision,
    compare_bool_result_type, compare_double_double, compare_double_long, compare_fast_decision, compare_long_double,
    compare_long_long, compare_slow_decision, convert_decision, identical_bool_result_type, identical_decision, is_true_value, legacy_type_known_id,
    concat_operand_decision, concat_result_decision, concat_overflow, ConcatOperandDecision, ConcatResultDecision, scalar_to_number_decision, ScalarToNumberDecision, increment_decision, decrement_decision, inc_dec_string_decision, not_identical_fast_decision, not_operand_decision, not_result_type, xor_operand_decision, xor_result_type,
    type_name_by_const, CompareBoolOp, CompareFastDecision, CompareSlowDecision, ConvertDecision, IdenticalDecision, BoolOperandDecision, IncDecDecision, IncDecStringDecision, IsTrueDecision, IsTrueInput, NotIdenticalDecision,
};
