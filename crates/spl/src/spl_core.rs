#![forbid(unsafe_code)]
//! Pure SPL directory-entry and iterator-flag decisions,
//! extracted on the pure-Rust line. Adapters own the
//! filesystem object / exception state; this kernel is the
//! exact upstream `spl_filesystem_is_dot`,
//! `spl_filesystem_is_invalid_or_dot` and
//! `spl_cit_check_flags` logic.

/// Directory entry name is "." or ".." (exact strcmp
/// semantics on the NUL-terminated name bytes).
pub fn is_dot(name: &[u8]) -> bool {
    name == b"." || name == b".."
}

/// Empty name, or a dot entry.
pub fn is_invalid_or_dot(name: &[u8]) -> bool {
    name.is_empty() || is_dot(name)
}

/// CachingIterator toString flag bits (upstream CIT_*).
pub const CIT_CALL_TOSTRING: i64 = 1;
pub const CIT_TOSTRING_USE_KEY: i64 = 2;
pub const CIT_TOSTRING_USE_CURRENT: i64 = 4;
pub const CIT_TOSTRING_USE_INNER: i64 = 8;
pub const CIT_CATCH_GET_CHILD: i64 = 16;

/// At most one of the four toString mode flags may be set;
/// other flag bits are ignored, as upstream.
pub fn cit_flags_valid(flags: i64) -> bool {
    let cnt = (flags & CIT_CALL_TOSTRING != 0) as i64
        + (flags & CIT_TOSTRING_USE_KEY != 0) as i64
        + (flags & CIT_TOSTRING_USE_CURRENT != 0) as i64
        + (flags & CIT_TOSTRING_USE_INNER != 0) as i64;
    cnt <= 1
}

/// The CATCH_GET_CHILD flag bit (adapter additionally
/// excludes unwind/graceful-exit exceptions).
pub fn cit_catch_get_child(flags: i64) -> bool {
    flags & CIT_CATCH_GET_CHILD != 0
}


/// SplFileObject::setMaxLineLen / ftruncate argument must
/// be greater than or equal to 0.
pub fn file_nonnegative_valid(value: i64) -> bool {
    value >= 0
}

/// SplFileObject::fread length must be greater than 0.
pub fn fread_length_valid(value: i64) -> bool {
    value > 0
}

/// CSV delimiter/enclosure must be a single character.
pub fn csv_char_len_valid(len: u64) -> bool {
    len == 1
}

/// RecursiveIteratorIterator::setMaxDepth must be greater
/// than or equal to -1 (above INT_MAX clamps upstream).
pub fn max_depth_valid(value: i64) -> bool {
    value >= -1
}

/// RecursiveTreeIterator prefix part range 0..=5.
pub fn prefix_part_valid(value: i64) -> bool {
    (0..=5).contains(&value)
}

/// LimitIterator offset must be greater than or equal to 0.
pub fn limit_offset_valid(value: i64) -> bool {
    value >= 0
}

/// LimitIterator count must be greater than or equal to -1.
pub fn limit_count_valid(value: i64) -> bool {
    value >= -1
}

/// RegexIterator mode range 0..<REGIT_MODE_MAX (5).
pub fn regex_mode_valid(value: i64) -> bool {
    (0..5).contains(&value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        assert!(is_dot(b"."));
        assert!(is_dot(b".."));
        assert!(!is_dot(b"..."));
        assert!(!is_dot(b".a"));
        assert!(!is_dot(b""));
        assert!(is_invalid_or_dot(b""));
        assert!(is_invalid_or_dot(b".."));
        assert!(!is_invalid_or_dot(b"a"));
        assert!(cit_flags_valid(0));
        assert!(cit_flags_valid(CIT_CALL_TOSTRING));
        assert!(cit_flags_valid(CIT_TOSTRING_USE_INNER | CIT_CATCH_GET_CHILD));
        assert!(!cit_flags_valid(CIT_CALL_TOSTRING | CIT_TOSTRING_USE_KEY));
        assert!(!cit_flags_valid(
            CIT_TOSTRING_USE_CURRENT | CIT_TOSTRING_USE_INNER
        ));
        // Unrelated high bits ignored.
        assert!(cit_flags_valid(CIT_CALL_TOSTRING | (1 << 40)));
        assert!(cit_catch_get_child(16));
        assert!(!cit_catch_get_child(15));

        assert!(file_nonnegative_valid(0));
        assert!(!file_nonnegative_valid(-1));
        assert!(fread_length_valid(1));
        assert!(!fread_length_valid(0));
        assert!(csv_char_len_valid(1));
        assert!(!csv_char_len_valid(0));
        assert!(!csv_char_len_valid(2));
        assert!(max_depth_valid(-1));
        assert!(!max_depth_valid(-2));
        assert!(prefix_part_valid(0));
        assert!(prefix_part_valid(5));
        assert!(!prefix_part_valid(6));
        assert!(!prefix_part_valid(-1));
        assert!(limit_offset_valid(0));
        assert!(!limit_offset_valid(-1));
        assert!(limit_count_valid(-1));
        assert!(!limit_count_valid(-2));
        assert!(regex_mode_valid(0));
        assert!(regex_mode_valid(4));
        assert!(!regex_mode_valid(5));
        assert!(!regex_mode_valid(-1));

    }
}
