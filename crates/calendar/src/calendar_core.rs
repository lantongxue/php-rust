#![forbid(unsafe_code)]
//! Pure calendar mode classification. Date arithmetic itself
//! lives in the php-calendar-algorithms crate.

/// jddayofweek mode: 1 = long name, 2 = short name, anything
/// else (including 0) = day number.
pub fn dow_mode(mode: i64) -> i64 {
    match mode {
        1 | 2 => mode,
        _ => 0,
    }
}

/// jdmonthname mode normalization: 1..=5 keep their meaning
/// (Gregorian long, Julian short, Julian long, Jewish, French),
/// anything else falls back to 0 (Gregorian short).
pub fn month_mode(mode: i64) -> i64 {
    match mode {
        1..=5 => mode,
        _ => 0,
    }
}

/// Jewish leap year: 13 months in the 19-year cycle table.
/// Caller guarantees year > 0 (upstream guard).
pub fn jewish_leap(year: i32, months_per_year: &[i32; 19]) -> bool {
    months_per_year[((year - 1) % 19) as usize] == 13
}

/// Calendar ID validation: CAL_GREGORIAN..CAL_FRENCH are
/// 0..CAL_NUM_CALS (4); cal_to_jd/jd_to_cal/cal_days_in_month/
/// cal_info share this guard.
pub fn calendar_id_valid(cal: i64) -> bool {
    (0..4).contains(&cal)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calendar_core_vectors() {
        assert_eq!(dow_mode(0), 0);
        assert_eq!(dow_mode(1), 1);
        assert_eq!(dow_mode(2), 2);
        assert_eq!(dow_mode(3), 0);
        assert_eq!(dow_mode(-1), 0);
        assert_eq!(month_mode(0), 0);
        assert_eq!(month_mode(1), 1);
        assert_eq!(month_mode(5), 5);
        assert_eq!(month_mode(6), 0);
        assert_eq!(month_mode(-2), 0);
        let table = [12, 12, 13, 12, 12, 13, 12, 13, 12, 12, 13, 12, 12, 13, 12, 12, 13, 12, 13];
        assert_eq!(jewish_leap(3, &table), true);
        assert_eq!(jewish_leap(4, &table), false);
        assert_eq!(jewish_leap(22, &table), true);
        assert_eq!(jewish_leap(19, &table), true);
        assert_eq!(jewish_leap(20, &table), false);
        assert!(calendar_id_valid(0) && calendar_id_valid(3));
        assert!(!calendar_id_valid(-1) && !calendar_id_valid(4));
    }
}
