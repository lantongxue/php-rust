#![forbid(unsafe_code)]
//! Pure cURL multi/share option classification for
//! ext/curl, extracted on the pure-Rust line. The adapter
//! owns libcurl calls and errors; this kernel only decides
//! which options are valid and of which kind, preserving
//! the upstream numeric option sets.

#[derive(Debug, PartialEq, Eq)]
pub enum MultiOption {
    /// Long-valued options passed straight to libcurl.
    Long,
    /// CURLMOPT_PUSHFUNCTION (20014), a PHP callable.
    PushFunction,
    Invalid,
}

pub fn multi_option_kind(option: i64) -> MultiOption {
    match option {
        3 | 6 | 30010 | 30009 | 7 | 8 | 13 | 16 => MultiOption::Long,
        20014 => MultiOption::PushFunction,
        _ => MultiOption::Invalid,
    }
}

/// CURLMOPT_PIPELINING (3) with the HTTP/1 pipelining bit
/// set triggers the upstream deprecation warning.
pub fn pipelining_http1_warning(option: i64, value: i64) -> bool {
    option == 3 && value & 1 != 0
}

/// Valid cURL share options are CURLSHOPT_SHARE (1) and
/// CURLSHOPT_UNSHARE (2).
pub fn valid_share_option(option: i64) -> bool {
    matches!(option, 1 | 2)
}

/// curl_multi_wait() timeout range 0..=INT_MAX/1000
/// seconds; NaN rejected by the upstream negated
/// conjunction, kept here.
pub fn multi_wait_timeout_valid(timeout: f64) -> bool {
    timeout >= 0.0 && timeout <= 2147483647.0 / 1000.0
}

/// CURLPROTO_FILE (1<<10) via CURLOPT_PROTOCOLS (181) or
/// CURLOPT_REDIR_PROTOCOLS (182) is blocked while an
/// open_basedir is set (adapter passes whether it is).
pub fn protocols_file_blocked(option: i64, open_basedir_set: bool, value: i64) -> bool {
    (option == 181 || option == 182) && open_basedir_set && value & (1 << 10) != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectors() {
        for opt in [3, 6, 7, 8, 13, 16, 30009, 30010] {
            assert_eq!(multi_option_kind(opt), MultiOption::Long, "{opt}");
        }
        assert_eq!(multi_option_kind(20014), MultiOption::PushFunction);
        for opt in [0, 1, 2, 4, 5, 20015, -1] {
            assert_eq!(multi_option_kind(opt), MultiOption::Invalid, "{opt}");
        }
        assert!(pipelining_http1_warning(3, 1));
        assert!(pipelining_http1_warning(3, 3));
        assert!(!pipelining_http1_warning(3, 2));
        assert!(!pipelining_http1_warning(6, 1));
        assert!(valid_share_option(1));
        assert!(valid_share_option(2));
        assert!(!valid_share_option(0));
        assert!(!valid_share_option(3));
        assert!(multi_wait_timeout_valid(0.0));
        assert!(multi_wait_timeout_valid(2147483.647));
        assert!(!multi_wait_timeout_valid(-0.1));
        assert!(!multi_wait_timeout_valid(2147483.648));
        assert!(!multi_wait_timeout_valid(f64::NAN));
        assert!(protocols_file_blocked(181, true, 1 << 10));
        assert!(protocols_file_blocked(182, true, (1 << 10) | 1));
        assert!(!protocols_file_blocked(181, false, 1 << 10));
        assert!(!protocols_file_blocked(181, true, 1));
        assert!(!protocols_file_blocked(180, true, 1 << 10));
    }
}
