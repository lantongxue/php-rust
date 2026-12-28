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
    }
}
