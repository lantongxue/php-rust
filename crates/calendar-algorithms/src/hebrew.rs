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

const HALAKIM_PER_MONTH: i64 = 29 * HALAKIM_PER_DAY + 13_753;
const MONTHS_BEFORE_CYCLE_YEAR: [i64; 19] = [
    0, 12, 24, 37, 49, 61, 74, 86, 99, 111, 123, 136, 148, 160, 173, 185, 197, 210, 222,
];
const HEBREW_EPOCH: i64 = 347_997;

fn new_year(year: i32) -> Option<i32> {
    let previous = year.checked_sub(1)?;
    let (molad_day, molad_time) = cycle_molad(u32::try_from(previous / 19).ok()?);
    let cycle_year = previous % 19;
    let months = *MONTHS_BEFORE_CYCLE_YEAR.get(usize::try_from(cycle_year).ok()?)?;
    let elapsed = molad_time + months * HALAKIM_PER_MONTH;
    // The PHP routine stores the postponed date in an int, not a zend_long.
    tishri_first(cycle_year, molad_day + elapsed / HALAKIM_PER_DAY,
        elapsed % HALAKIM_PER_DAY).map(|day| day as i32)
}

/// Preserves PHP's permissive forward rule, including Adar aliasing and
/// accepting day 30 for a month with only 29 actual days.
pub fn hebrew_to_sdn(year: i32, month: i32, day: i32) -> Option<i64> {
    if !(1..(i32::MAX - 1)).contains(&year)
        || !(1..=30).contains(&day)
        || !(1..=13).contains(&month) {
        return None;
    }
    let from_first = |anchor: i32, offset: i32| {
        // Preserve the existing fixed-width intermediate result without
        // relying on release-mode overflow behavior.
        i64::from(anchor.wrapping_add(day).wrapping_add(offset)) + HEBREW_EPOCH
    };
    let next = || new_year(year + 1);
    Some(match month {
        1 => from_first(new_year(year)?, -1),
        2 => from_first(new_year(year)?, 29),
        3 => {
            let start = new_year(year)?;
            let length = next()?.wrapping_sub(start);
            from_first(start, if matches!(length, 355 | 385) { 59 } else { 58 })
        }
        4..=6 => {
            let leap = matches!((year - 1) % 19, 2 | 5 | 7 | 10 | 13 | 16 | 18);
            let adar = if leap { 59 } else { 29 };
            let offset = [237, 208, 178][(month - 4) as usize];
            from_first(next()?, -offset - adar)
        }
        7..=13 => {
            let offset = [207, 178, 148, 119, 89, 60, 30][(month - 7) as usize];
            from_first(next()?, -offset)
        }
        _ => return None,
    })
}

const LAST_HEBREW_SDN: i64 = 324_542_846;

/// Returns the canonical date for a day in PHP's supported reverse range.
pub fn sdn_to_hebrew(serial: i64) -> Option<(i32, i32, i32)> {
    if !(HEBREW_EPOCH + 1..=LAST_HEBREW_SDN).contains(&serial) {
        return None;
    }
    let days = serial - HEBREW_EPOCH;
    // Estimate using the exact mean year over a 19-year cycle, then
    // correct using postponed starts of the adjacent years.
    let elapsed_years = (days - 1) * 19 * HALAKIM_PER_DAY / HALAKIM_PER_METONIC_CYCLE;
    let mut year = i32::try_from(elapsed_years).ok()? + 1;
    let mut start = i64::from(new_year(year)?);
    while days < start {
        year -= 1;
        start = i64::from(new_year(year)?);
    }
    let mut end = i64::from(new_year(year + 1)?);
    while days >= end {
        year += 1;
        start = end;
        end = i64::from(new_year(year + 1)?);
    }
    let length = end - start;
    let leap = length >= 383;
    let heshvan = if matches!(length, 355 | 385) { 30 } else { 29 };
    let kislev = if matches!(length, 353 | 383) { 29 } else { 30 };
    let first_adar = if leap { 30 } else { 0 };
    let months = [30, heshvan, kislev, 29, 30, first_adar, 29, 30, 29, 30, 29, 30, 29];
    let mut offset = days - start;
    for (month, length) in (1..=13).zip(months) {
        if offset < length {
            return Some((year, month, i32::try_from(offset + 1).ok()?));
        }
        offset -= length;
    }
    None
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

    #[test]
    fn forward_keeps_month_aliasing_and_permissive_days() {
        assert_eq!(hebrew_to_sdn(5783, 6, 1), hebrew_to_sdn(5783, 7, 1));
        assert_eq!(hebrew_to_sdn(5784, 7, 1).unwrap() -
            hebrew_to_sdn(5784, 6, 1).unwrap(), 30);
        assert!(hebrew_to_sdn(5783, 7, 30).is_some());
        assert_eq!(hebrew_to_sdn(5783, 7, 31), None);
    }

    #[test]
    fn forward_retains_legacy_width_and_asymmetric_bounds() {
        assert_eq!(hebrew_to_sdn(1, 1, 1), Some(347_998));
        assert_eq!(hebrew_to_sdn(6_000_000, 1, 1), Some(-2_103_138_727));
        assert_eq!(hebrew_to_sdn(i32::MAX - 2, 1, 1), Some(-1_617_090_478));
        assert_eq!(hebrew_to_sdn(i32::MAX - 1, 1, 1), None);
        assert_eq!(hebrew_to_sdn(0, 1, 1), None);
    }

    #[test]
    fn reverse_honors_historical_limits_and_canonical_adar() {
        assert_eq!(sdn_to_hebrew(347_997), None);
        assert_eq!(sdn_to_hebrew(347_998), Some((1, 1, 1)));
        assert_eq!(sdn_to_hebrew(LAST_HEBREW_SDN), Some((887_605, 12, 13)));
        assert_eq!(sdn_to_hebrew(LAST_HEBREW_SDN + 1), None);
        assert_eq!(sdn_to_hebrew(i64::MAX), None);
        for (y, m, canonical) in [(5783, 6, 7), (5783, 7, 7), (5784, 6, 6), (5784, 7, 7)] {
            assert_eq!(hebrew_to_sdn(y, m, 1).and_then(sdn_to_hebrew), Some((y, canonical, 1)));
        }
    }

    #[test]
    fn reverse_round_trips_three_complete_cycles() {
        let start = hebrew_to_sdn(5758, 1, 1).unwrap();
        let end = hebrew_to_sdn(5758 + 3 * 19, 1, 1).unwrap();
        for serial in start..end {
            let (y, m, d) = sdn_to_hebrew(serial).unwrap();
            assert_eq!(hebrew_to_sdn(y, m, d), Some(serial));
        }
    }
}
