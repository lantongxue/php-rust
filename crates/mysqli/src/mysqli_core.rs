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
    }
}
