const SECONDS_PER_DAY: i64 = 86_400;
pub const UNIX_EPOCH_JULIAN_DAY: i64 = 2_440_588;
pub const MAX_TIMESTAMP_JULIAN_DAY: i64 = UNIX_EPOCH_JULIAN_DAY + i64::MAX / SECONDS_PER_DAY;

/// Converts a Julian day number to seconds at UTC midnight.
/// PHP's jdtounix does not accept dates earlier than the Unix epoch.
pub fn julian_day_to_timestamp(day: i64) -> Option<i64> {
    if !(UNIX_EPOCH_JULIAN_DAY..=MAX_TIMESTAMP_JULIAN_DAY).contains(&day) {
        return None;
    }
    Some((day - UNIX_EPOCH_JULIAN_DAY) * SECONDS_PER_DAY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_and_next_day() {
        assert_eq!(julian_day_to_timestamp(UNIX_EPOCH_JULIAN_DAY), Some(0));
        assert_eq!(
            julian_day_to_timestamp(UNIX_EPOCH_JULIAN_DAY + 1),
            Some(86_400)
        );
        assert_eq!(julian_day_to_timestamp(UNIX_EPOCH_JULIAN_DAY - 1), None);
    }

    #[test]
    fn timestamp_overflow_boundaries() {
        assert_eq!(
            julian_day_to_timestamp(MAX_TIMESTAMP_JULIAN_DAY),
            Some(i64::MAX - i64::MAX % SECONDS_PER_DAY)
        );
        assert_eq!(
            julian_day_to_timestamp(MAX_TIMESTAMP_JULIAN_DAY + 1),
            None
        );
        assert_eq!(julian_day_to_timestamp(i64::MIN), None);
        assert_eq!(julian_day_to_timestamp(i64::MAX), None);
    }
}
