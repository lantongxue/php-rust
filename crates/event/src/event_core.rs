#![forbid(unsafe_code)]
//! Pure event classification logic.

/// EventBufferEvent SSL state validity: BUFFEREVENT_SSL_OPEN (0),
/// BUFFEREVENT_SSL_CONNECTING (1) or BUFFEREVENT_SSL_ACCEPTING (2).
pub fn is_valid_ssl_state(state: i64) -> bool {
    state == 0 || state == 1 || state == 2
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
    }
}
