#![forbid(unsafe_code)]
//! Pure mysqli option-type classification.

/// Expected zval type for a MYSQLI_OPT_* / related option code:
/// IS_LONG (4), IS_STRING (6), or IS_NULL (1) for unknown options.
pub fn options_get_option_zval_type(option: i32) -> i32 {
    match option {
        // Upstream long-valued option codes.
        202 | 203 | 201 | 0 | 8 | 2 | 9 | 11 | 12 | 21 | 1 | 37 => 4,
        4 | 5 | 3 | 7 | 35 | 43 => 6,
        _ => 1,
    }
}


/// Fetch mode: MYSQLI_ASSOC(1)/NUM(2)/BOTH(3) only.
pub fn fetch_mode_valid(mode: i64) -> bool { (1..=3).contains(&mode) }
/// Result mode: USE_RESULT(1) with optional ASYNC(8), or
/// STORE_RESULT(0) with optional ASYNC|STORE_RESULT_COPY_DATA(16).
pub fn result_mode_valid(mode: i64) -> bool {
    mode & !8 == 1 || mode & !(8 | 16) == 0
}
/// Transaction flags: upstream only rejects negatives.
pub fn trans_flags_valid(flags: i64) -> bool { flags >= 0 }
/// Stmt attr value (UPDATE_MAX_LENGTH / CURSOR_TYPE): 0 or 1.
pub fn stmt_attr_mode_valid(mode: i64) -> bool { matches!(mode, 0 | 1) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mysqli_core_vectors() {
        for opt in [202, 203, 201, 0, 8, 2, 9, 11, 12, 21, 1, 37] {
            assert_eq!(options_get_option_zval_type(opt), 4, "opt {opt}");
        }
        for opt in [4, 5, 3, 7, 35, 43] {
            assert_eq!(options_get_option_zval_type(opt), 6, "opt {opt}");
        }
        assert_eq!(options_get_option_zval_type(999), 1);
        assert_eq!(options_get_option_zval_type(-1), 1);
        assert!(fetch_mode_valid(1) && fetch_mode_valid(2) && fetch_mode_valid(3));
        assert!(!fetch_mode_valid(0) && !fetch_mode_valid(4) && !fetch_mode_valid(-1));
        for m in [0, 8, 16, 24, 1, 9] { assert!(result_mode_valid(m), "{m}"); }
        for m in [2, 17, 25, -1, -8] { assert!(!result_mode_valid(m), "{m}"); }
        assert!(trans_flags_valid(0) && trans_flags_valid(999) && !trans_flags_valid(-1));
        assert!(stmt_attr_mode_valid(0) && stmt_attr_mode_valid(1));
        assert!(!stmt_attr_mode_valid(2) && !stmt_attr_mode_valid(-1));
    }
}
