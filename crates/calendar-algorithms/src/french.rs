// French Republican calendar arithmetic adapted from PHP Calendar.
// Copyright 1993-1995, Scott E. Lee, all rights reserved.
// Permission granted to use, copy, modify, distribute and sell so long as
// the above copyright and this permission statement are retained in all
// copies. THERE IS NO WARRANTY - USE AT YOUR OWN RISK.
const OFFSET: i64 = 2_375_474;
const FIRST_VALID: i64 = 2_375_840;
const LAST_VALID: i64 = 2_380_952;
const FOUR_YEAR_DAYS: i64 = 1_461;
const MONTH_DAYS: i64 = 30;

/// Keeps PHP's permissive day validation, including in month 13.
pub fn french_to_sdn(year: i32, month: i32, day: i32) -> Option<i64> {
    if !(1..=14).contains(&year) || !(1..=13).contains(&month) || !(1..=30).contains(&day) {
        return None;
    }
    Some(OFFSET + i64::from(year) * FOUR_YEAR_DAYS / 4 + i64::from(month - 1) * MONTH_DAYS + i64::from(day))
}

/// The reverse conversion accepts only the historical serial day range.
pub fn sdn_to_french(serial: i64) -> Option<(i32, i32, i32)> {
    if !(FIRST_VALID..=LAST_VALID).contains(&serial) {
        return None;
    }
    let ticks = (serial - OFFSET) * 4 - 1;
    let year = ticks / FOUR_YEAR_DAYS;
    let day_of_year = ticks % FOUR_YEAR_DAYS / 4;
    Some((year as i32, (day_of_year / MONTH_DAYS + 1) as i32, (day_of_year % MONTH_DAYS + 1) as i32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn historical_bounds_and_permissive_forward_conversion() {
        assert_eq!(sdn_to_french(FIRST_VALID - 1), None);
        assert_eq!(sdn_to_french(FIRST_VALID), Some((1, 1, 1)));
        assert_eq!(sdn_to_french(LAST_VALID), Some((14, 13, 5)));
        assert_eq!(french_to_sdn(14, 13, 5), Some(LAST_VALID));
        assert_eq!(french_to_sdn(14, 13, 6), Some(LAST_VALID + 1));
        assert_eq!(sdn_to_french(LAST_VALID + 1), None);
        assert!(french_to_sdn(14, 13, 30).is_some());
        assert_eq!(french_to_sdn(14, 13, 31), None);
        assert_eq!(french_to_sdn(15, 1, 1), None);
    }

    #[test]
    fn every_supported_reverse_day_round_trips() {
        for serial in FIRST_VALID..=LAST_VALID {
            let (year, month, day) = sdn_to_french(serial).unwrap();
            assert_eq!(french_to_sdn(year, month, day), Some(serial));
        }
    }
}
