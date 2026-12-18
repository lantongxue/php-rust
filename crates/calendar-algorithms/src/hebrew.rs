// Adapted from PHP Calendar, Copyright 1993-1995, Scott E. Lee, all rights reserved.
// Permission granted to use, copy, modify, distribute and sell so long as
// the above copyright and this permission statement are retained in all
// copies. THERE IS NO WARRANTY - USE AT YOUR OWN RISK.
const HALAKIM_PER_DAY: i64 = 25_920;
const HALAKIM_PER_METONIC_CYCLE: i64 = (29 * HALAKIM_PER_DAY + 13_753) * 235;

/// Returns the day and time of the new moon at the start of a 19-year cycle.
pub fn cycle_molad(cycle: u32) -> (i64, i64) {
    // Even the largest u32 cycle fits the i64 multiplication.
    let elapsed = 31_524 + i64::from(cycle) * HALAKIM_PER_METONIC_CYCLE;
    (elapsed / HALAKIM_PER_DAY, elapsed % HALAKIM_PER_DAY)
}

/// Applies the Hebrew calendar's traditional new-year postponements.
pub fn tishri_first(metonic_year: i32, day: i64, halakim: i64) -> Option<i64> {
    let mut day = day;
    let mut weekday = day % 7;
    let leap = matches!(metonic_year, 2 | 5 | 7 | 10 | 13 | 16 | 18);
    let prev_leap = matches!(metonic_year, 3 | 6 | 8 | 11 | 14 | 17 | 0);
    if halakim >= 19_440 || (!leap && weekday == 2 && halakim >= 9_924)
        || (prev_leap && weekday == 1 && halakim >= 16_789)
    {
        day = day.checked_add(1)?;
        weekday = (weekday + 1) % 7;
    }
    if matches!(weekday, 0 | 3 | 5) {
        day = day.checked_add(1)?;
    }
    Some(day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle_zero_and_later_cycles_are_split_into_days() {
        assert_eq!(cycle_molad(0), (1, 5_604));
        for cycle in [1, 7, 100, i32::MAX as u32, u32::MAX] {
            let (days, remainder) = cycle_molad(cycle);
            assert!((0..HALAKIM_PER_DAY).contains(&remainder));
            assert_eq!(days * HALAKIM_PER_DAY + remainder,
                31_524 + i64::from(cycle) * HALAKIM_PER_METONIC_CYCLE);
        }
    }

    #[test]
    fn tishri_postponement_thresholds_are_inclusive() {
        assert_eq!(tishri_first(0, 2, 9_923), Some(2));
        assert_eq!(tishri_first(0, 2, 9_924), Some(4));
        assert_eq!(tishri_first(2, 2, 9_924), Some(2));
        assert_eq!(tishri_first(0, 1, 16_788), Some(1));
        assert_eq!(tishri_first(0, 1, 16_789), Some(2));
        assert_eq!(tishri_first(2, 4, 19_439), Some(4));
        assert_eq!(tishri_first(2, 4, 19_440), Some(6));
    }
}
