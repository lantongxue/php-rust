#![forbid(unsafe_code)]

// Gregorian arithmetic adapted from PHP's Calendar extension.
// Copyright 1993–1995, Scott E. Lee, all rights reserved.
// Permission granted to use, copy, modify, distribute and sell so long as
// the above copyright and this permission statement are retained in all
// copies. THERE IS NO WARRANTY - USE AT YOUR OWN RISK.

pub mod easter;
pub mod french;
pub mod hebrew;
pub mod julian;
pub mod unix;

const GREGORIAN_OFFSET: i64 = 32_045;
const CENTURY_TICKS: i64 = 146_097;
const FOUR_YEAR_TICKS: i64 = 1_461;
const FIVE_MONTH_TICKS: i64 = 153;

/// Converts the PHP calendar's Gregorian date to a serial day.
/// As in PHP, day values up to 31 are accepted and may roll into the next month.
pub fn gregorian_to_sdn(year: i32, month: i32, day: i32) -> Option<i64> {
    if year == 0
        || !(-4714..=i32::MAX - 4800).contains(&year)
        || !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || (year == -4714 && (month, day) < (11, 25))
    {
        return None;
    }

    // The arithmetic uses years starting March 1, with year zero internally.
    let calendar_year = i64::from(year) + 4800 + i64::from(year < 0);
    let (march_year, march_month) = if month <= 2 {
        (calendar_year - 1, i64::from(month) + 9)
    } else {
        (calendar_year, i64::from(month) - 3)
    };
    let days = march_year / 100 * CENTURY_TICKS / 4
        + march_year % 100 * FOUR_YEAR_TICKS / 4
        + (march_month * FIVE_MONTH_TICKS + 2) / 5
        + i64::from(day)
        - GREGORIAN_OFFSET;
    Some(days)
}

/// Converts a serial day into Gregorian year, month, and day (no year zero).
pub fn sdn_to_gregorian(serial_day: i64) -> Option<(i32, i32, i32)> {
    if !(1..=i64::MAX / 4 - GREGORIAN_OFFSET).contains(&serial_day) {
        return None;
    }
    let elapsed = (serial_day + GREGORIAN_OFFSET) * 4 - 1;
    let century = elapsed / CENTURY_TICKS;
    let four_year_clock = (elapsed % CENTURY_TICKS / 4) * 4 + 3;
    let year_in_century = four_year_clock / FOUR_YEAR_TICKS;
    // Preserve the original conservative overflow guard at the 32-bit year boundary.
    if century > i64::from(i32::MAX / 100) - year_in_century {
        return None;
    }

    let month_clock = 5 * (four_year_clock % FOUR_YEAR_TICKS / 4 + 1) - 3;
    let march_month = month_clock / FIVE_MONTH_TICKS;
    let day = month_clock % FIVE_MONTH_TICKS / 5 + 1;
    let (year, month) = if march_month < 10 {
        (century * 100 + year_in_century, march_month + 3)
    } else {
        (century * 100 + year_in_century + 1, march_month - 9)
    };
    let year = year - 4800;
    let year = if year <= 0 { year - 1 } else { year };
    Some((i32::try_from(year).ok()?, i32::try_from(month).ok()?, i32::try_from(day).ok()?))
}

pub fn day_of_week(serial_day: i64) -> u8 {
    ((serial_day.rem_euclid(7) + 1) % 7) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gregorian_epoch_and_bce_boundary() {
        assert_eq!(gregorian_to_sdn(-4714, 11, 24), None);
        assert_eq!(gregorian_to_sdn(-4714, 11, 25), Some(1));
        assert_eq!(sdn_to_gregorian(1), Some((-4714, 11, 25)));
        let last_bce = gregorian_to_sdn(-1, 12, 31).unwrap();
        assert_eq!(sdn_to_gregorian(last_bce + 1), Some((1, 1, 1)));
        assert_eq!(gregorian_to_sdn(0, 1, 1), None);
    }

    #[test]
    fn leap_years_and_permissive_rollover() {
        for (year, march_day) in [(1900, 1), (2000, 0), (2100, 1), (2400, 0)] {
            let feb29 = gregorian_to_sdn(year, 2, 29).unwrap();
            let expected = if march_day == 0 { (year, 2, 29) } else { (year, 3, 1) };
            assert_eq!(sdn_to_gregorian(feb29), Some(expected));
        }
        assert_eq!(gregorian_to_sdn(2000, 13, 1), None);
        assert_eq!(gregorian_to_sdn(2000, 2, 32), None);
    }

    #[test]
    fn serial_and_year_limits() {
        for sdn in [i64::MIN, -1, 0, i64::MAX / 4, i64::MAX] {
            assert_eq!(sdn_to_gregorian(sdn), None);
        }
        assert_eq!(gregorian_to_sdn(i32::MIN, 1, 1), None);
        assert_eq!(gregorian_to_sdn(i32::MAX, 1, 1), None);
        assert_eq!(gregorian_to_sdn(1970, 1, 1), Some(2_440_588));
        assert_eq!(sdn_to_gregorian(2_440_588), Some((1970, 1, 1)));
    }

    #[test]
    fn weekday_wraps_signed_serials_without_overflow() {
        assert_eq!(day_of_week(2_440_588), 4);
        assert_eq!((-3..=3).map(day_of_week).collect::<Vec<_>>(), [5, 6, 0, 1, 2, 3, 4]);
        assert_eq!(day_of_week(i64::MAX), day_of_week(i64::MAX - 7));
        assert_eq!(day_of_week(i64::MIN), day_of_week(i64::MIN + 7));
    }
}
