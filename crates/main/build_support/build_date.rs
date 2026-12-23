//! Portable UTC formatter for PHP_BUILD_DATE. No shell, libc, or timezone data.
#![forbid(unsafe_code)]

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn leap_year(year: u64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

pub fn format_utc(seconds: u64) -> Result<String, &'static str> {
    // Four-digit years keep the traditional 20-byte PHP build date format.
    if seconds >= 253_402_300_800 {
        return Err("timestamp exceeds year 9999");
    }
    let mut day = seconds / 86_400;
    let mut year = 1970;
    loop {
        let days_in_year = if leap_year(year) { 366 } else { 365 };
        if day < days_in_year {
            break;
        }
        day -= days_in_year;
        year += 1;
    }
    let days_per_month = [
        31, if leap_year(year) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31,
    ];
    let mut month = 0;
    while day >= days_per_month[month] {
        day -= days_per_month[month];
        month += 1;
    }
    let hour = seconds / 3_600 % 24;
    let minute = seconds / 60 % 60;
    let second = seconds % 60;
    Ok(format!(
        "{} {:>2} {year:04} {hour:02}:{minute:02}:{second:02}",
        MONTHS[month],
        day + 1
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_english_utc_format() {
        assert_eq!(format_utc(0).unwrap(), "Jan  1 1970 00:00:00");
        assert_eq!(format_utc(951_827_696).unwrap(), "Feb 29 2000 12:34:56");
        assert_eq!(format_utc(4_107_542_400).unwrap(), "Mar  1 2100 00:00:00");
        assert_eq!(format_utc(253_402_300_799).unwrap(), "Dec 31 9999 23:59:59");
        assert!(format_utc(253_402_300_800).is_err());
    }
}
