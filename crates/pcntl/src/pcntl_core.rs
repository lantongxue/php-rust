#![forbid(unsafe_code)]
//! Pure pcntl argument classification logic.

/// pcntl_signal signo lower bound (checked separately from the
/// upper bound upstream, with distinct messages).
pub fn signo_at_least_one(signo: i64) -> bool {
    signo >= 1
}

/// pcntl_signal signo upper bound: signo < num_signals.
pub fn signo_below(signo: i64, num_signals: i64) -> bool {
    signo < num_signals
}

/// Signal range 1..=sigmax (inclusive upper bound).
pub fn signo_in_range(signo: i64, sigmax: i64) -> bool {
    signo >= 1 && signo <= sigmax
}

/// Signal set membership range 1 <= signal < num_signals
/// (exclusive upper bound, unlike signo_in_range).
pub fn signal_in_set(signal: i64, num_signals: i64) -> bool {
    signal >= 1 && signal < num_signals
}

/// pcntl_sigprocmask how: SIG_BLOCK (0), SIG_UNBLOCK (1) or
/// SIG_SETMASK (2).
pub fn how_valid(how: i64) -> bool {
    how == 0 || how == 1 || how == 2
}

/// pcntl_sigtimedwait nanoseconds range 0 <= nsec < 1e9.
pub fn nsec_valid(nsec: i64) -> bool {
    nsec >= 0 && nsec < 1_000_000_000
}

/// CPU id range 0 <= cpu < maxcpus.
pub fn cpu_valid(cpu: i64, maxcpus: i64) -> bool {
    cpu >= 0 && cpu < maxcpus
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pcntl_core_vectors() {
        assert!(!signo_at_least_one(0));
        assert!(signo_at_least_one(1));
        assert!(signo_below(64, 65));
        assert!(!signo_below(65, 65));
        assert!(signo_in_range(1, 64));
        assert!(signo_in_range(64, 64));
        assert!(!signo_in_range(65, 64));
        assert!(!signo_in_range(0, 64));
        assert!(signal_in_set(64, 65));
        assert!(!signal_in_set(65, 65));
        assert!(how_valid(0));
        assert!(how_valid(2));
        assert!(!how_valid(3));
        assert!(nsec_valid(999_999_999));
        assert!(!nsec_valid(1_000_000_000));
        assert!(!nsec_valid(-1));
        assert!(cpu_valid(0, 8));
        assert!(!cpu_valid(8, 8));
        assert!(!cpu_valid(-1, 8));
    }
}
