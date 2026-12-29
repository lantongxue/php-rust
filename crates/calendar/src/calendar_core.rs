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


/// cal_days_in_month/cal_to_jd month guard: 1..=INT32_MAX-1
/// (the +1 month step in cal_days_in_month must stay in i32).
pub fn month_arg_valid(month: i64) -> bool {
    (1..=i32::MAX as i64 - 1).contains(&month)
}

/// cal_days_in_month/cal_to_jd year guard: only an upper bound,
/// negative years are accepted upstream.
pub fn year_arg_valid(year: i64) -> bool {
    year <= i32::MAX as i64 - 1
}

/// Full i32 range guard (cal_to_jd day, jewishtojd year).
pub fn int32_arg_valid(v: i64) -> bool {
    (i32::MIN as i64..=i32::MAX as i64).contains(&v)
}


/// easter_date/easter_days year classification, upstream
/// order: 1 outside 1..=max_year, 2 gm year before 1970,
/// 3 gm year after 2_000_000_000, else 0. Non-gm years
/// above 2_000_000_000 are accepted up to max_year.
pub fn easter_year_error(year: i64, max_year: i64, gm: bool) -> i32 {
    if year <= 0 || year > max_year {
        1
    } else if gm && year < 1970 {
        2
    } else if gm && year > 2_000_000_000 {
        3
    } else {
        0
    }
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
        assert!(month_arg_valid(1) && month_arg_valid(2147483646));
        assert!(!month_arg_valid(0) && !month_arg_valid(2147483647));
        assert!(year_arg_valid(-100000) && year_arg_valid(2147483646));
        assert!(!year_arg_valid(2147483647));
        assert!(int32_arg_valid(-2147483648) && int32_arg_valid(2147483647));
        assert!(!int32_arg_valid(-2147483649) && !int32_arg_valid(2147483648));
        assert_eq!(easter_year_error(2024, 7378697629483820644, true), 0);
        assert_eq!(easter_year_error(0, 100, false), 1);
        assert_eq!(easter_year_error(-5, 100, true), 1);
        assert_eq!(easter_year_error(101, 100, false), 1);
        assert_eq!(easter_year_error(1969, 100000, true), 2);
        assert_eq!(easter_year_error(1970, 100000, true), 0);
        assert_eq!(easter_year_error(1969, 100000, false), 0);
        assert_eq!(easter_year_error(2000000000, 3000000000, true), 0);
        assert_eq!(easter_year_error(2000000001, 3000000000, true), 3);
        assert_eq!(easter_year_error(2000000001, 3000000000, false), 0);
    }
}
