// Julian arithmetic adapted from PHP Calendar.
// Copyright 1993–1995, Scott E. Lee, all rights reserved.
// Permission granted to use, copy, modify, distribute and sell so long as
// the above copyright and this permission statement are retained in all
// copies. THERE IS NO WARRANTY - USE AT YOUR OWN RISK.
const OFFSET: i64 = 32_083;
const FOUR_YEAR_DAYS: i64 = 1_461;
const FIVE_MONTH_DAYS: i64 = 153;

pub fn julian_to_sdn(year: i32, month: i32, day: i32) -> Option<i64> {
    if year == 0
        || !(-4713..=i32::MAX - 4800).contains(&year)
        || !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || (year, month, day) == (-4713, 1, 1)
    {
        return None;
    }
    let year = i64::from(year) + 4800 + i64::from(year < 0);
    let (year, month) = if month <= 2 {
        (year - 1, i64::from(month) + 9)
    } else {
        (year, i64::from(month) - 3)
    };
    Some(year * FOUR_YEAR_DAYS / 4 + (month * FIVE_MONTH_DAYS + 2) / 5
        + i64::from(day) - OFFSET)
}

pub fn sdn_to_julian(serial_day: i64) -> Option<(i32, i32, i32)> {
    let elapsed = serial_day.checked_mul(4)?.checked_add(OFFSET * 4 - 1)?;
    if serial_day <= 0 {
        return None;
    }
    let march_year = elapsed / FOUR_YEAR_DAYS;
    i32::try_from(march_year).ok()?;
    let month_clock = (elapsed % FOUR_YEAR_DAYS / 4 + 1) * 5 - 3;
    let march_month = month_clock / FIVE_MONTH_DAYS;
    let day = month_clock % FIVE_MONTH_DAYS / 5 + 1;
    let (year, month) = if march_month < 10 {
        (march_year, march_month + 3)
    } else {
        (march_year + 1, march_month - 9)
    };
    let year = year - 4800;
    Some((i32::try_from(year - i64::from(year <= 0)).ok()?, month as i32, day as i32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_and_bce() {
        assert_eq!(julian_to_sdn(-4713, 1, 1), None);
        assert_eq!(julian_to_sdn(-4713, 1, 2), Some(1));
        assert_eq!(sdn_to_julian(1), Some((-4713, 1, 2)));
        let last_bce = julian_to_sdn(-1, 12, 31).unwrap();
        assert_eq!(sdn_to_julian(last_bce + 1), Some((1, 1, 1)));
        assert_eq!(julian_to_sdn(0, 1, 1), None);
    }

    #[test]
    fn julian_leap_year_and_rolled_days() {
        let last_feb = julian_to_sdn(1900, 2, 29).unwrap();
        assert_eq!(sdn_to_julian(last_feb), Some((1900, 2, 29)));
        assert_eq!(julian_to_sdn(1900, 2, 30), Some(last_feb + 1));
        assert_eq!(sdn_to_julian(last_feb + 1), Some((1900, 3, 1)));
    }

    #[test]
    fn serial_limits() {
        for invalid in [i64::MIN, -1, 0, i64::MAX / 4, i64::MAX] {
            assert_eq!(sdn_to_julian(invalid), None);
        }
        let last_year = i32::MAX - 4800;
        let serial = julian_to_sdn(last_year, 12, 31).unwrap();
        assert_eq!(sdn_to_julian(serial), Some((last_year, 12, 31)));
        assert_eq!(julian_to_sdn(last_year + 1, 1, 1), None);
    }
}
