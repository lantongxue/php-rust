#![forbid(unsafe_code)]
//! Pure event classification logic.

/// EventBufferEvent SSL state validity: BUFFEREVENT_SSL_OPEN (0),
/// BUFFEREVENT_SSL_CONNECTING (1) or BUFFEREVENT_SSL_ACCEPTING (2).
pub fn is_valid_ssl_state(state: i64) -> bool {
    state == 0 || state == 1 || state == 2
}


/// EventBuffer position / max_bytes / size arguments must be
/// greater than or equal to 0.
pub fn nonnegative_valid(value: i64) -> bool {
    value >= 0
}

/// Negative size/howmuch is the upstream "all available"
/// sentinel for EventBuffer read/write length selection.
pub fn negative_sentinel(value: i64) -> bool {
    value < 0
}

/// Event signal number range 0 <= signum < NSIG (0 is allowed
/// upstream, unlike pcntl).
pub fn signum_valid(signum: i64, nsig: i64) -> bool {
    signum >= 0 && signum < nsig
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_core_vectors() {
        assert!(is_valid_ssl_state(0));
        assert!(is_valid_ssl_state(1));
        assert!(is_valid_ssl_state(2));
        assert!(!is_valid_ssl_state(3));
        assert!(!is_valid_ssl_state(-1));

        assert!(nonnegative_valid(0));
        assert!(nonnegative_valid(100));
        assert!(!nonnegative_valid(-1));
        assert!(negative_sentinel(-1));
        assert!(!negative_sentinel(0));
        assert!(signum_valid(0, 65));
        assert!(signum_valid(64, 65));
        assert!(!signum_valid(65, 65));
        assert!(!signum_valid(-1, 65));

    }
}
