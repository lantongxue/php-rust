//! Portable wall-clock conversion for SAPI request timestamps.
#![forbid(unsafe_code)]

use std::time::{SystemTime, UNIX_EPOCH};

/// Keep the previous POSIX timeval precision and normalize pre-epoch times.
pub(super) fn unix_seconds_at_micros(now: SystemTime) -> f64 {
    const MICROS: i128 = 1_000_000;
    let micros = match now.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_micros() as i128,
        Err(e) => -(e.duration().as_nanos().div_ceil(1_000) as i128),
    };
    micros.div_euclid(MICROS) as f64 + micros.rem_euclid(MICROS) as f64 / MICROS as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn preserves_whole_seconds_and_truncates_submicroseconds() {
        assert_eq!(unix_seconds_at_micros(UNIX_EPOCH), 0.0);
        let now = UNIX_EPOCH + Duration::new(1_800_000_000, 123_456_999);
        assert_eq!(unix_seconds_at_micros(now), 1_800_000_000.0 + 0.123456);
    }

    #[test]
    fn normalizes_pre_epoch_floor() {
        let now = UNIX_EPOCH - Duration::new(1, 234_567_001);
        assert_eq!(unix_seconds_at_micros(now), -2.0 + 0.765432);
        assert_eq!(unix_seconds_at_micros(UNIX_EPOCH - Duration::from_secs(1)), -1.0);
    }
}
